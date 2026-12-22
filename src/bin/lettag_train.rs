//! lettag_train DICT.tsv OUT.ltag [--epochs N] [--bits B] [--val VAL.tsv] [--max-phones M] [--min-count K]
//!
//! Trains a letter tagger (`polyg2p::lettag`) from a pronunciation dictionary: `word TAB phone phone ...`, one reading
//! per line. 1. EM aligns every letter with 0..M phones; 2. the frequent (letter, phones) pairs become the candidate
//! labels; 3. an averaged perceptron with beam search and max-violation updates learns the choice; 4. the weights are
//! rounded to i8 and the training words the tagger still gets wrong are stored as exceptions.
use polyg2p::lettag::{clash, slot, weight, Ctx, Hist, LetTag, PAD};
use std::collections::HashMap;

const BEAM: usize = 6;

/// Letter class: consonant 2, vowel sign 3, virama 4, independent vowel 5, nasal / visarga sign 6, other 7.
fn class(c: char) -> u8 {
    let x = c as u32;
    match x {
        0x0D85..=0x0D96 => 5,
        0x0D9A..=0x0DC6 => 2,
        0x0DCA => 4,
        0x0DCF..=0x0DDF => 3,
        0x0D82..=0x0D83 => 6,
        0x0900..=0x0D7F => match x & 0x7F {
            0x01..=0x03 | 0x3C => 6,
            0x05..=0x14 | 0x60 | 0x61 => 5,
            0x15..=0x39 | 0x58..=0x5F => 2,
            0x3E..=0x4C => 3,
            0x4D => 4,
            0x70 | 0x71 => 6,
            _ => 7,
        },
        _ if polyg2p::lettag::is_vowel(c) => 5,
        _ => 7,
    }
}

/// A bare consonant letter does not start with a vowel: the inherent vowel belongs to the consonant it follows. Only a
/// letter under a virama may (ya-phala: `ব্যবহার` bæ..).
fn fits(w: &[char], i: usize, p: &[String]) -> bool {
    let vowel_first = p.first().and_then(|x| x.chars().next()).is_some_and(polyg2p::lettag::is_vowel);
    !(vowel_first && class(w[i]) == 2 && !(i > 0 && class(w[i - 1]) == 4))
}

type Table = HashMap<char, HashMap<String, f64>>;

fn key(p: &[String]) -> String {
    p.join(" ")
}

/// Best alignment under `t`; `None` if the word cannot be aligned.
fn viterbi(w: &[char], p: &[String], t: &Table, m: usize) -> Option<Vec<String>> {
    let (n, k) = (w.len(), p.len());
    let mut s = vec![vec![f64::NEG_INFINITY; k + 1]; n + 1];
    let mut b = vec![vec![0usize; k + 1]; n + 1];
    s[0][0] = 0.0;
    for i in 0..n {
        let Some(row) = t.get(&w[i]) else { return None };
        for j in 0..=k {
            if s[i][j] == f64::NEG_INFINITY {
                continue;
            }
            for l in 0..=m.min(k - j) {
                if !fits(w, i, &p[j..j + l]) {
                    continue;
                }
                if let Some(&q) = row.get(&key(&p[j..j + l])) {
                    let v = s[i][j] + q.max(1e-30).ln();
                    if v > s[i + 1][j + l] {
                        s[i + 1][j + l] = v;
                        b[i + 1][j + l] = l;
                    }
                }
            }
        }
    }
    if s[n][k] == f64::NEG_INFINITY {
        return None;
    }
    let mut out = vec![String::new(); n];
    let mut j = k;
    for i in (1..=n).rev() {
        let l = b[i][j];
        out[i - 1] = key(&p[j - l..j]);
        j -= l;
    }
    Some(out)
}

fn em(d: &[(Vec<char>, Vec<String>)], m: usize, rounds: usize) -> Table {
    let mut t: Table = HashMap::new();
    for r in 0..rounds {
        let mut cnt: Table = HashMap::new();
        for (w, p) in d {
            let (n, k) = (w.len(), p.len());
            let q = |i: usize, j: usize, l: usize| -> f64 {
                if !fits(w, i, &p[j..j + l]) {
                    return 0.0;
                }
                if r == 0 {
                    // one phone per letter is the prior, silent letters and pairs cost more
                    return [0.3, 1.0, 0.1, 0.01, 0.001][l.min(4)];
                }
                t.get(&w[i]).and_then(|x| x.get(&key(&p[j..j + l]))).copied().unwrap_or(0.0)
            };
            let mut f = vec![vec![0.0; k + 1]; n + 1];
            let mut g = vec![vec![0.0; k + 1]; n + 1];
            f[0][0] = 1.0;
            for i in 0..n {
                for j in 0..=k {
                    if f[i][j] > 0.0 {
                        for l in 0..=m.min(k - j) {
                            f[i + 1][j + l] += f[i][j] * q(i, j, l);
                        }
                    }
                }
            }
            g[n][k] = 1.0;
            for i in (0..n).rev() {
                for j in 0..=k {
                    for l in 0..=m.min(k - j) {
                        g[i][j] += q(i, j, l) * g[i + 1][j + l];
                    }
                }
            }
            let z = f[n][k];
            if z <= 0.0 {
                continue;
            }
            for i in 0..n {
                for j in 0..=k {
                    for l in 0..=m.min(k - j) {
                        let v = f[i][j] * q(i, j, l) * g[i + 1][j + l] / z;
                        if v > 1e-9 {
                            *cnt.entry(w[i]).or_default().entry(key(&p[j..j + l])).or_default() += v;
                        }
                    }
                }
            }
        }
        for row in cnt.values_mut() {
            let s: f64 = row.values().sum();
            row.values_mut().for_each(|v| *v /= s);
            row.retain(|_, v| *v > 1e-7);
        }
        t = cnt;
    }
    t
}

fn read(path: &str) -> Vec<(Vec<char>, Vec<String>)> {
    std::fs::read_to_string(path)
        .expect(path)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(w, p)| (w.chars().collect(), p.split_whitespace().map(String::from).collect()))
        .collect()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str, d: usize| a.iter().position(|x| x == k).map(|i| a[i + 1].parse().unwrap()).unwrap_or(d);
    let (epochs, bits, m, minc) = (opt("--epochs", 12), opt("--bits", 20) as u32, opt("--max-phones", 3), opt("--min-count", 4));
    let val = a.iter().position(|x| x == "--val").map(|i| read(&a[i + 1])).unwrap_or_default();
    let d = read(&a[0]);
    let mut t = em(&d, m, 12);
    // candidate labels: pairs seen often enough in the best alignments; words that need a rarer one are left out
    let mut cnt: HashMap<char, HashMap<String, usize>> = HashMap::new();
    for (w, p) in &d {
        if let Some(al) = viterbi(w, p, &t, m) {
            for (c, l) in w.iter().zip(al) {
                *cnt.entry(*c).or_default().entry(l).or_default() += 1;
            }
        }
    }
    for (c, row) in cnt.iter_mut() {
        let tot: usize = row.values().sum();
        let best = *row.values().max().unwrap();
        row.retain(|_, v| *v == best || (*v >= minc && *v * 5000 > tot));
        t.get_mut(c).unwrap().retain(|l, _| row.contains_key(l));
    }
    let mut labels: Vec<String> = cnt.values().flat_map(|r| r.keys().cloned()).collect();
    labels.sort();
    labels.dedup();
    let id: HashMap<&str, u16> = labels.iter().enumerate().map(|(i, l)| (l.as_str(), i as u16)).collect();
    let mut letters: HashMap<char, (u8, Vec<u16>)> = HashMap::new();
    for (c, row) in &cnt {
        let mut v: Vec<(usize, u16)> = row.iter().map(|(l, &n)| (n, id[l.as_str()])).collect();
        v.sort_by(|a, b| b.cmp(a));
        letters.insert(*c, (class(*c), v.into_iter().map(|x| x.1).collect()));
    }
    let mut data: Vec<(Vec<char>, Vec<u16>)> = Vec::new();
    let mut dropped: Vec<&(Vec<char>, Vec<String>)> = Vec::new();
    for x in &d {
        let legal = |al: &Vec<String>| {
            let ctx = Ctx::new(&x.0, class);
            !(1..al.len()).any(|i| clash(&ctx.k, i + PAD, &al[i - 1], &al[i]))
        };
        match viterbi(&x.0, &x.1, &t, m).filter(legal) {
            Some(al) => data.push((x.0.clone(), al.iter().map(|l| id[l.as_str()]).collect())),
            None => dropped.push(x),
        }
    }
    let show: Vec<String> = dropped.iter().take(40).map(|(w, p)| format!("{} {}", w.iter().collect::<String>(), p.join(""))).collect();
    eprintln!("{} words, {} aligned, {} labels, {} letters; left out: {}", d.len(), data.len(), labels.len(), letters.len(), show.join(", "));
    // the tagger works on joined strings; keep the token form for the exception list
    let joined: Vec<String> = labels.iter().map(|l| l.replace(' ', "")).collect();
    let mut lt = LetTag::blank(bits, joined.clone(), letters);

    let size = 1usize << bits;
    let (mut w, mut acc) = (vec![0f32; size], vec![0f32; size]);
    let mut step = 1f32;
    let mut order: Vec<usize> = (0..data.len()).collect();
    let mut rng = 0x2545_F491_4F6C_DD1Du64;
    for ep in 0..epochs {
        for i in (1..order.len()).rev() {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            order.swap(i, (rng % (i as u64 + 1)) as usize);
        }
        let mut wrong = 0;
        for &ix in &order {
            let (x, gold) = &data[ix];
            step += 1.0;
            if let Some((g, b)) = violation(&lt, x, gold, &w) {
                wrong += 1;
                for (path, sign) in [(&g, 1f32), (&b, -1f32)] {
                    for s in path {
                        w[*s] += sign;
                        acc[*s] += sign * step;
                    }
                }
            }
        }
        let avg: Vec<f32> = w.iter().zip(&acc).map(|(w, a)| w - a / step).collect();
        eprintln!("epoch {ep}: {wrong} wrong while training; val {:.2}%", 100.0 * accuracy(&lt, &val, &avg));
    }
    let avg: Vec<f32> = w.iter().zip(&acc).map(|(w, a)| w - a / step).collect();
    // i8 with the scale that keeps all but the largest 0.02 % of the weights unclipped
    let mut mags: Vec<f32> = avg.iter().map(|x| x.abs()).filter(|x| *x > 1e-3).collect();
    mags.sort_by(f32::total_cmp);
    let top = mags.get(mags.len().saturating_sub(1 + mags.len() / 5000)).copied().unwrap_or(1.0);
    lt.weights = avg.iter().map(|x| (x.signum() * (x.abs() / top).sqrt() * 127.0).round().clamp(-127.0, 127.0) as i8).collect();
    eprintln!("non-zero {} of {}; i8 val {:.2}%", lt.weights.iter().filter(|&&x| x != 0).count(), size, 100.0 * accuracy(&lt, &val, &lt.weights.iter().map(|&x| weight(x)).collect::<Vec<_>>()));
    let q: Vec<f32> = lt.weights.iter().map(|&x| weight(x)).collect();
    // exceptions: training words whose reading differs, first reading of a word wins
    let mut ex = String::new();
    let mut seen = std::collections::HashSet::new();
    let mut n_ex = 0;
    for (w, p) in &d {
        let ws: String = w.iter().collect();
        if !seen.insert(ws.clone()) {
            continue;
        }
        let got = lt.tag(w, &|s| q[s]).map(|v| v.iter().map(|&l| joined[l as usize].as_str()).collect::<String>());
        if got.as_deref() != Some(&p.concat()) {
            // phones per letter from the loose EM table when it aligns, else all on the first letter
            let al = viterbi(w, p, &t, m).unwrap_or_else(|| {
                let mut v = vec![String::new(); w.len()];
                v[0] = p.join(" ");
                v
            });
            ex += &format!("{ws}\t{}\n", al.iter().map(|x| if x.is_empty() { "_".to_string() } else { x.replace(' ', "") }).collect::<Vec<_>>().join(" "));
            n_ex += 1;
        }
    }
    eprintln!("{n_ex} exceptions, {} bytes", ex.len());
    std::fs::write(&a[1], lt.to_bytes(&ex)).unwrap();
    if a.iter().any(|x| x == "--errors") {
        for (x, p) in &val {
            let got = lt.tag(x, &|s| q[s]).map(|v| v.iter().map(|&l| lt.labels[l as usize].as_str()).collect::<String>()).unwrap_or_default();
            if got != p.concat() {
                println!("{}\t{got}\t{}", x.iter().collect::<String>(), p.concat());
            }
        }
    }
}

fn accuracy(lt: &LetTag, val: &[(Vec<char>, Vec<String>)], w: &[f32]) -> f64 {
    let mut gold: HashMap<&Vec<char>, Vec<String>> = HashMap::new();
    for (x, p) in val {
        gold.entry(x).or_default().push(p.concat());
    }
    let ok = gold.iter().filter(|(x, g)| lt.tag(x, &|s| w[s]).is_some_and(|v| g.contains(&v.iter().map(|&l| lt.labels[l as usize].as_str()).collect::<String>()))).count();
    ok as f64 / gold.len().max(1) as f64
}

/// Beam search next to the gold path: the prefix where the best wrong path leads the gold one by most
/// (max-violation). Returns the weight slots of both prefixes, or nothing when the gold path wins.
fn violation(lt: &LetTag, x: &[char], gold: &[u16], w: &[f32]) -> Option<(Vec<usize>, Vec<usize>)> {
    let ctx = Ctx::new(x, |c| lt.letters[&c].0);
    struct St {
        s: f32,
        h: Hist,
        ok: bool,
        from: usize,
        lab: u16,
    }
    let mut trail: Vec<Vec<St>> = Vec::new();
    let start = [St { s: 0.0, h: Hist::default(), ok: true, from: 0, lab: 0 }];
    let (mut ff, mut hf) = (Vec::new(), Vec::new());
    let mut gs = 0f32;
    let mut gh = Hist::default();
    let mut worst: Option<(f32, usize)> = None;
    for (i, c) in x.iter().enumerate() {
        let cands = &lt.letters[c].1;
        ctx.fixed(i, &mut ff);
        let single = cands.len() == 1;
        let base: Vec<f32> = cands.iter().map(|&l| if single { 0.0 } else { ff.iter().map(|&f| w[slot(f, l, lt.bits)]).sum() }).collect();
        let hist = |h: &Hist, l: u16, hf: &mut Vec<u64>| -> f32 {
            if single {
                return 0.0;
            }
            ctx.history(i, h, hf);
            hf.iter().map(|&f| w[slot(f, l, lt.bits)]).sum()
        };
        let prev: &[St] = trail.last().map(|v| v.as_slice()).unwrap_or(&start);
        let mut next = Vec::with_capacity(prev.len() * cands.len());
        for (j, st) in prev.iter().enumerate() {
            for (&l, &b) in cands.iter().zip(&base) {
                // margin: a wrong label is lent one point
                if i > 0 && clash(&ctx.k, i + PAD, &lt.labels[st.lab as usize], &lt.labels[l as usize]) {
                    continue;
                }
                let cost = if l == gold[i] { 0.0 } else { 1.0 };
                next.push(St { s: st.s + b + cost + hist(&st.h, l, &mut hf), h: st.h.push(l, &lt.labels[l as usize]), ok: st.ok && l == gold[i], from: j, lab: l });
            }
        }
        let gb = base[cands.iter().position(|&l| l == gold[i]).unwrap()];
        gs += gb + hist(&gh, gold[i], &mut hf);
        gh = gh.push(gold[i], &lt.labels[gold[i] as usize]);
        next.sort_by(|a, b| b.s.total_cmp(&a.s));
        next.truncate(BEAM);
        if !next[0].ok {
            let v = next[0].s - gs;
            if v > 0.0 && worst.is_none_or(|(b, _)| v >= b) {
                worst = Some((v, i));
            }
        }
        trail.push(next);
    }
    let (_, end) = worst?;
    let mut bad = vec![0u16; end + 1];
    let mut j = 0;
    for i in (0..=end).rev() {
        bad[i] = trail[i][j].lab;
        j = trail[i][j].from;
    }
    let mut slots = |path: &[u16]| {
        let mut v = Vec::new();
        let mut h = Hist::default();
        for (i, &l) in path.iter().enumerate() {
            if lt.letters[&x[i]].1.len() > 1 {
                ctx.fixed(i, &mut ff);
                ctx.history(i, &h, &mut hf);
                v.extend(ff.iter().chain(&hf).map(|&f| slot(f, l, lt.bits)));
            }
            h = h.push(l, &lt.labels[l as usize]);
        }
        v
    };
    Some((slots(&gold[..=end]), slots(&bad)))
}
