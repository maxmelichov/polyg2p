//! Letter-to-sound trees (src/l2s.rs) trained on a word list: EM alignment of letters with phones, then a small forest of
//! decision trees per letter. Seconds to minutes on one core.
//!
//!     train_l2s words.tsv out.l2s [--trees N] [--gain BITS] [--bag %] [--feat %] [--vowels aeiou...]
//!         [--exceptions exc.tsv]                   the training words the trees misread (what a lexicon has to list)
//!         [--forms forms.tsv --forms-out o.tsv]    form<TAB>headword -> form<TAB>reading, sharing the headword's sounds
//!         [--test held.tsv [--show N]]             exact match and phone error rate on words left out of the training
//!
//! words.tsv: word<TAB>IPA, with the stress marks right before the vowel.
use polyg2p::l2s::{self, L2s, NF};
use std::collections::HashMap;
use std::io::Write;

fn read(path: &str) -> Vec<(Vec<char>, Vec<String>)> {
    std::fs::read_to_string(path).expect("read").lines().filter_map(|l| {
        let mut it = l.split('\t');
        let (w, p) = (it.next()?, it.next()?);
        let ph = phones(p);
        if w.is_empty() || ph.is_empty() { None } else { Some((w.chars().collect(), ph)) }
    }).collect()
}

/// ˈɑː -> one phone: stress mark, base, length / stød / combining marks
fn phones(p: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut pre = String::new();
    for c in p.chars() {
        match c {
            'ˈ' | 'ˌ' => pre.push(c),
            'ː' | 'ˀ' | '\u{0300}'..='\u{036f}' if !out.is_empty() && pre.is_empty() => out.last_mut().unwrap().push(c),
            _ => { let mut s = std::mem::take(&mut pre); s.push(c); out.push(s) }
        }
    }
    out
}

struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }

const MAXC: usize = 3;
static FR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(60);

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let trees: usize = opt("--trees").map_or(1, |x| x.parse().unwrap());
    let gain: f64 = opt("--gain").map_or(8.0, |x| x.parse().unwrap());
    let topk: usize = opt("--topk").map_or(4, |x| x.parse().unwrap());
    let bag: u64 = opt("--bag").map_or(80, |x| x.parse().unwrap());
    if let Some(x) = opt("--feat") { FR.store(x.parse().unwrap(), std::sync::atomic::Ordering::Relaxed); }
    let vowels = opt("--vowels").unwrap_or("aeiouyæøåäöüéèêëíïóôúàáâ".into());
    let t0 = std::time::Instant::now();
    let data = read(&a[1]);
    // phone ids
    let mut phid: HashMap<String, u16> = HashMap::new();
    let mut lets: HashMap<char, usize> = HashMap::new();
    for (w, p) in &data { for &c in w { *lets.entry(c).or_default() += 1 } for x in p { let n = phid.len() as u16; phid.entry(x.clone()).or_insert(n); } }
    let mut letters: Vec<char> = lets.iter().filter(|x| *x.1 >= 20).map(|x| *x.0).collect();
    letters.sort();
    let mut names = vec![String::new(); phid.len()];
    for (k, &v) in &phid { names[v as usize] = k.clone(); }
    let enc: Vec<(Vec<u16>, Vec<u16>)> = data.iter().filter(|(w, p)| w.iter().all(|c| letters.contains(c)) && p.len() <= 3 * w.len())
        .map(|(w, p)| (w.iter().map(|c| letters.iter().position(|x| x == c).unwrap() as u16).collect(), p.iter().map(|x| phid[x]).collect())).collect();
    eprintln!("{} words, {} letters, {} phones", enc.len(), letters.len(), names.len());
    // --- alignment: letter -> chunk of 0..=3 phones, EM ---
    let key = |l: u16, c: &[u16]| -> u64 { let mut k = l as u64; for x in c { k = k << 12 | (*x as u64 + 1) } k << 2 | c.len() as u64 };
    let prior = [1.0f64, 1.0, 0.05, 0.002];
    let mut prob: HashMap<u64, f64> = HashMap::new();
    let step = (enc.len() / 60000).max(1);
    for it in 0..8 {
        let mut cnt: HashMap<u64, f64> = HashMap::new();
        let mut tot = vec![0f64; letters.len()];
        let mut ll = 0f64;
        for (w, p) in enc.iter().step_by(step) {
            let (n, m) = (w.len(), p.len());
            let g = |i: usize, j: usize, l: usize| -> f64 {
                prior[l] * if it == 0 { 1.0 / names.len() as f64 } else { prob.get(&key(w[i], &p[j..j + l])).copied().unwrap_or(0.0) }
            };
            let mut f = vec![vec![0f64; m + 1]; n + 1];
            let mut b = vec![vec![0f64; m + 1]; n + 1];
            f[0][0] = 1.0; b[n][m] = 1.0;
            for i in 0..n { for j in 0..=m { if f[i][j] > 0.0 { for l in 0..=MAXC.min(m - j) { f[i + 1][j + l] += f[i][j] * g(i, j, l); } } } }
            let z = f[n][m];
            if z <= 0.0 { continue; }
            ll += z.ln();
            for i in (0..n).rev() { for j in 0..=m { let mut s = 0.0; for l in 0..=MAXC.min(m - j) { s += g(i, j, l) * b[i + 1][j + l]; } b[i][j] = s; } }
            for i in 0..n { for j in 0..=m { if f[i][j] > 0.0 { for l in 0..=MAXC.min(m - j) {
                let q = f[i][j] * g(i, j, l) * b[i + 1][j + l] / z;
                if q > 1e-9 { *cnt.entry(key(w[i], &p[j..j + l])).or_default() += q; tot[w[i] as usize] += q; }
            } } } }
        }
        prob = cnt.into_iter().map(|(k, v)| { let c = (k & 3) as u32; (k, v / tot[(k >> 2 >> (12 * c)) as usize]) }).collect();
        eprintln!("em {it} ll {ll:.0} ({:.1}s)", t0.elapsed().as_secs_f32());
    }
    // --- Viterbi alignment of every word -> training rows ---
    let mut chunk_id: HashMap<Vec<u16>, u16> = HashMap::new();
    let mut chunks: Vec<String> = Vec::new();
    let mut model = L2s { letters: letters.clone(), vowel: letters.iter().map(|&c| vowels.contains(c)).collect(), trees, ..Default::default() };
    let mut rows: Vec<Vec<([u16; NF], u16)>> = vec![Vec::new(); letters.len()];
    let mut lost = 0;
    let forms = opt("--forms");
    let mut aligned: HashMap<String, Vec<u16>> = HashMap::new();
    // --align-out FILE: word<TAB>mean log probability per letter of its best alignment; a low one is a misplaced or misread
    // row of the source
    let mut scores = String::new();
    for (w, p) in &enc {
        let (n, m) = (w.len(), p.len());
        let mut d = vec![vec![(f64::NEG_INFINITY, 0u8); m + 1]; n + 1];
        d[0][0].0 = 0.0;
        for i in 0..n { for j in 0..=m { if d[i][j].0 > f64::NEG_INFINITY { for l in 0..=MAXC.min(m - j) {
            let q = prob.get(&key(w[i], &p[j..j + l])).copied().unwrap_or(0.0) * prior[l];
            if q <= 1e-12 { continue; }
            let v = d[i][j].0 + q.ln();
            if v > d[i + 1][j + l].0 { d[i + 1][j + l] = (v, l as u8); }
        } } } }
        if opt("--align-out").is_some() {
            scores.push_str(&format!("{}\t{:.3}\n", w.iter().map(|&x| letters[x as usize]).collect::<String>(), d[n][m].0.max(-99.0 * n as f64) / n as f64));
        }
        if d[n][m].0 == f64::NEG_INFINITY { lost += 1; continue; }
        let (mut j, mut seq) = (m, vec![0u16; n]);
        for i in (0..n).rev() {
            let l = d[i + 1][j].1 as usize;
            let c = p[j - l..j].to_vec();
            j -= l;
            let nid = chunks.len() as u16;
            seq[i] = *chunk_id.entry(c.clone()).or_insert_with(|| { chunks.push(c.iter().map(|&x| names[x as usize].as_str()).collect()); nid });
        }
        if forms.is_some() { aligned.insert(w.iter().map(|&x| letters[x as usize]).collect(), seq.clone()); }
        let ids: Vec<u16> = w.iter().map(|x| x + 1).collect();
        let mut st = 0u16;
        for i in 0..n {
            let mut f = model.static_feats(&ids, i);
            f[11] = if i > 0 { seq[i - 1] + 1 } else { 0 };
            f[12] = if i > 1 { seq[i - 2] + 1 } else { 0 };
            f[13] = st;
            rows[w[i] as usize].push((f, seq[i]));
            if chunks[seq[i] as usize].contains('ˈ') { st = 1; }
        }
    }
    if let Some(f) = opt("--align-out") {
        std::fs::write(f, scores).unwrap();
        return;
    }
    model.chunks = chunks;
    eprintln!("aligned, {lost} words not alignable, {} chunks ({:.1}s)", model.chunks.len(), t0.elapsed().as_secs_f32());
    // --- trees ---
    let mut dists: HashMap<Vec<(u16, u8)>, u32> = HashMap::new();
    let mut rng = Rng(88172645463325252);
    for (l, rs) in rows.iter().enumerate() {
        for t in 0..trees {
            let idx: Vec<u32> = if trees == 1 { (0..rs.len() as u32).collect() } else { (0..rs.len()).filter(|_| rng.next() % 100 < bag).map(|x| x as u32).collect() };
            let feats: u32 = (1 << NF) - 1;
            let root = model.nodes.len() as u32;
            model.roots.push(root);
            grow(rs, idx, &mut model, &mut dists, gain, topk, if t == 0 { None } else { Some(&mut rng) }, feats);
        }
        let _ = l;
    }
    eprintln!("{} nodes, {} distributions, {} probs ({:.1}s)", model.nodes.len(), model.dists.len(), model.probs.len(), t0.elapsed().as_secs_f32());
    // --- write ---
    let mut o: Vec<u8> = Vec::new();
    o.extend(b"PGLS"); o.extend(1u32.to_le_bytes()); o.extend((trees as u32).to_le_bytes());
    o.extend((letters.len() as u32).to_le_bytes());
    for (i, &c) in letters.iter().enumerate() { o.extend(((c as u32) << 1 | model.vowel[i] as u32).to_le_bytes()); }
    o.extend((model.chunks.len() as u32).to_le_bytes());
    for c in &model.chunks { o.push(c.len() as u8); o.extend(c.as_bytes()); }
    for r in &model.roots { o.extend(r.to_le_bytes()); }
    o.extend((model.nodes.len() as u32).to_le_bytes());
    for n in &model.nodes { o.push(n.feat); if n.feat == 0xff { o.extend(&n.yes.to_le_bytes()[..3]) } else { o.extend(n.value.to_le_bytes()); o.extend(&n.no.to_le_bytes()[..3]) } }
    o.extend((model.dists.len() as u32).to_le_bytes());
    for &(a, c) in &model.dists { o.push(c as u8); for &(x, p) in &model.probs[a as usize..a as usize + c as usize] { o.extend(x.to_le_bytes()); o.push(p); } }
    std::fs::File::create(&a[2]).unwrap().write_all(&o).unwrap();
    eprintln!("{} bytes", o.len());
    let m = L2s::parse(&o).expect("parse");
    if let Some(f) = opt("--exceptions") {
        // the training words the trees do not reproduce: what the lexicon has to list
        let mut o = String::new(); let mut k = 0;
        for (w, p) in &data { let w: String = w.iter().collect(); let g = p.concat(); if m.read(&w) != g { o.push_str(&format!("{w}\t{g}\n")); k += 1; } }
        std::fs::write(&f, o).unwrap();
        eprintln!("{k} of {} training words read differently -> {f}", data.len());
    }
    if let Some(f) = forms {
        // form<TAB>lemma: letters the form shares with its lemma (same neighbours) keep the lemma's sounds
        let mut o = String::new();
        for l in std::fs::read_to_string(&f).unwrap().lines() {
            let Some((form, lemma)) = l.split_once('\t') else { continue };
            let Some(al) = aligned.get(lemma) else { continue };
            let (a, b): (Vec<char>, Vec<char>) = (lemma.chars().collect(), form.chars().collect());
            let mut d = vec![vec![0u16; b.len() + 1]; a.len() + 1];
            for i in (0..a.len()).rev() { for j in (0..b.len()).rev() { d[i][j] = if a[i] == b[j] { d[i + 1][j + 1] + 1 } else { d[i + 1][j].max(d[i][j + 1]) }; } }
            let mut map = vec![usize::MAX; b.len()];
            let (mut i, mut j) = (0, 0);
            while i < a.len() && j < b.len() { if a[i] == b[j] { map[j] = i; i += 1; j += 1; } else if d[i + 1][j] >= d[i][j + 1] { i += 1 } else { j += 1 } }
            let at = |v: &[char], k: i64| -> char { if k < 0 || k >= v.len() as i64 { '#' } else { v[k as usize] } };
            let forced: Vec<Option<u16>> = (0..b.len()).map(|j| { let i = map[j]; if i == usize::MAX { return None; }
                let ok = at(&a, i as i64 - 1) == at(&b, j as i64 - 1) && at(&a, i as i64 + 1) == at(&b, j as i64 + 1);
                if ok { Some(al[i]) } else { None } }).collect();
            if b.iter().any(|c| !letters.contains(c)) { continue; }
            let mut r = m.read_forced(form, &forced);
            // the stressed vowel of the headword is not in the form (weid, of ausweiden): read it as a word of its own
            if !r.contains('ˈ') { r = m.read(form); }
            o.push_str(&format!("{form}\t{r}\n"));
        }
        std::fs::write(opt("--forms-out").expect("--forms-out"), o).unwrap();
    }
    if let Some(f) = opt("--test") {
        let (mut n, mut ok, mut ns, mut okv) = (0, 0, 0, 0);
        let mut show = 0;
        let strip = |s: &str| s.replace(['ˈ', 'ˌ'], "");
        let mut dist = 0usize; let mut plen = 0usize;
        for (w, p) in read(&f) {
            let w: String = w.into_iter().collect();
            let g: String = p.concat();
            let h = m.read(&w);
            n += 1;
            ok += (h == g) as usize;
            ns += (strip(&h) == strip(&g)) as usize;
            okv += (h.replace('ˌ', "") == g.replace('ˌ', "")) as usize;
            let (x, y) = (phones(&strip(&h)), phones(&strip(&g)));
            dist += edit(&x, &y); plen += y.len();
            if h != g && show < opt("--show").map_or(0, |x| x.parse().unwrap()) { show += 1; println!("{w}\t{h}\t{g}"); }
        }
        eprintln!("test {n}: exact {:.1}%  primary stress ok {:.1}%  segments {:.1}%  PER {:.2}% ({:.1}s)", 100.0 * ok as f64 / n as f64, 100.0 * okv as f64 / n as f64, 100.0 * ns as f64 / n as f64, 100.0 * dist as f64 / plen as f64, t0.elapsed().as_secs_f32());
    }
}

fn edit(a: &[String], b: &[String]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, y) in b.iter().enumerate() { cur.push((prev[j] + (x != y) as usize).min(prev[j + 1] + 1).min(cur[j] + 1)); }
        prev = cur;
    }
    prev[b.len()]
}

fn leaf(rs: &[([u16; NF], u16)], idx: &[u32], m: &mut L2s, dists: &mut HashMap<Vec<(u16, u8)>, u32>, topk: usize) {
    let mut c: HashMap<u16, u32> = HashMap::new();
    for &i in idx { *c.entry(rs[i as usize].1).or_default() += 1; }
    let mut v: Vec<(u16, u32)> = c.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(topk);
    let n = idx.len().max(1) as f64 + 0.5;
    let mut d: Vec<(u16, u8)> = v.iter().map(|&(c, k)| (c, (-(k as f64 / n).log2() * 16.0).round().clamp(0.0, 255.0) as u8)).collect();
    if d.is_empty() { d.push((0, 255)); }
    let id = *dists.entry(d.clone()).or_insert_with(|| { m.dists.push((m.probs.len() as u32, d.len() as u16)); m.probs.extend(&d); m.dists.len() as u32 - 1 });
    m.nodes.push(l2s::Node { feat: 0xff, value: 0, yes: id, no: 0 });
}

fn xlogx(x: f64) -> f64 { if x <= 0.0 { 0.0 } else { x * x.log2() } }

fn grow(rs: &[([u16; NF], u16)], idx: Vec<u32>, m: &mut L2s, dists: &mut HashMap<Vec<(u16, u8)>, u32>, gain: f64, topk: usize, mut rng: Option<&mut Rng>, feats: u32) {
    // class counts
    let mut cls: HashMap<u16, u32> = HashMap::new();
    for &i in &idx { let n = cls.len() as u32; cls.entry(rs[i as usize].1).or_insert(n); }
    let k = cls.len();
    if k <= 1 || idx.len() < 4 { return leaf(rs, &idx, m, dists, topk); }
    let y: Vec<u32> = idx.iter().map(|&i| cls[&rs[i as usize].1]).collect();
    let mut total = vec![0u32; k];
    for &c in &y { total[c as usize] += 1; }
    let n = idx.len() as f64;
    let h0 = xlogx(n) - total.iter().map(|&c| xlogx(c as f64)).sum::<f64>();
    let mut best = (0.0f64, 0usize, 0u16);
    let mask = match rng.as_mut() { None => feats, Some(r) => { let mut mk = 0u32; for f in 0..NF { if r.next() % 100 < FR.load(std::sync::atomic::Ordering::Relaxed) { mk |= 1 << f } } mk } };
    for f in 0..NF {
        if mask >> f & 1 == 0 { continue; }
        let mut slot: HashMap<u16, u32> = HashMap::new();
        let mut cnt: Vec<u32> = Vec::new();
        for (q, &i) in idx.iter().enumerate() {
            let v = rs[i as usize].0[f];
            let nn = slot.len() as u32;
            let s = *slot.entry(v).or_insert_with(|| { cnt.resize((nn as usize + 1) * k, 0); nn });
            cnt[s as usize * k + y[q] as usize] += 1;
        }
        if slot.len() < 2 { continue; }
        for (&v, &s) in &slot {
            let c = &cnt[s as usize * k..(s as usize + 1) * k];
            let (mut a, mut hy, mut hn) = (0f64, 0f64, 0f64);
            for (q, &x) in c.iter().enumerate() { a += x as f64; hy += xlogx(x as f64); hn += xlogx((total[q] - x) as f64); }
            let g = h0 - (xlogx(a) - hy) - (xlogx(n - a) - hn);
            if g > best.0 + 1e-9 || (g > best.0 - 1e-9 && (f, v) < (best.1, best.2)) { best = (g, f, v); }
        }
    }
    if best.0 < gain { return leaf(rs, &idx, m, dists, topk); }
    let (yes, no): (Vec<u32>, Vec<u32>) = idx.iter().partition(|&&i| rs[i as usize].0[best.1] == best.2);
    drop(idx);
    let at = m.nodes.len();
    m.nodes.push(l2s::Node { feat: best.1 as u8, value: best.2, yes: at as u32 + 1, no: 0 });
    match rng {
        None => { grow(rs, yes, m, dists, gain, topk, None, feats); m.nodes[at].no = m.nodes.len() as u32; grow(rs, no, m, dists, gain, topk, None, feats); }
        Some(r) => { grow(rs, yes, m, dists, gain, topk, Some(r), feats); m.nodes[at].no = m.nodes.len() as u32; grow(rs, no, m, dists, gain, topk, Some(r), feats); }
    }
}
