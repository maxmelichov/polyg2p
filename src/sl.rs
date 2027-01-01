//! Slovenian grapheme-to-phoneme: rules, notation shared with `cs.rs` / `pl.rs`.
//!
//! Rules (Wikipedia, "Slovene phonology", and the Wiktionary Slovene pronunciation appendix,
//! both CC BY-SA, read 2026-11-28):
//! * `č š ž` = `tʃ ʃ ʒ`, `c` = `ts`, `h` = `x`, `dž` = `dʒ`, `v` is `ʋ` before a vowel and the glide
//!   `u̯` before a consonant or at the end of a word, `n` is `ŋ` before `k g`; a word-final `l` after a vowel
//!   is `u̯` too (bil, rekel, misel), except in loans (`final_l_glide`);
//! * `r` between consonants is syllabic and written `ər`;
//! * obstruents devoice at the end of a word and assimilate in voicing to the next obstruent;
//! * stress, vowel length (`ː`, only under stress) and the vowel quality of `e o` (`ɛ e ə`, `ɔ o`) are
//!   lexical. With the optional data pack, `sl.lex` (word -> finished IPA), `sl.sfx` (ending -> stressed
//!   vowel counted from the end) and `sl.vq` (context -> vowel symbol) supply them; the lexicon wins,
//!   `sfx` and `vq` guess for words outside it; an optional character-level stress tagger (`sl_stress.g2p`)
//!   replaces the ending statistics for the stress of those words. Without the pack the stress follows a
//!   table of endings and frequent words (`data/sl_stress.txt`), a fleeting `e` is `ə`, every other `e o` is open and nothing is long. The pitch accent is not written.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::lexicon::Lexicon;
use crate::stress::Accents;
use crate::tagger::{load_g2pt, Encoder, Lin};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "vejica";
/// Letter names for acronyms (a, be, ce, de, e, ef, ge, ha, i, je, ka, el, em, en, o, pe, ku, er, es, te, u, ve, dvojni ve, iks, ipsilon, ze).
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "bɛ", "tsɛ", "dɛ", "ɛ", "ɛf", "ɡɛ", "xa", "i", "jɛ", "ka", "ɛl", "ɛm", "ɛn", "ɔ", "pɛ", "ku", "ɛr", "ɛs", "tɛ", "u",
    "ʋɛ", "dʋɔjniʋɛ", "iks", "ipsilɔn", "zɛ",
]);

/// Clitics and one-letter prepositions read without a stress mark.
const UNSTRESSED: &[&str] = &[
    "in", "a", "k", "s", "z", "v", "o", "u", "na", "za", "od", "do", "po", "pri", "ob", "iz", "ali", "da", "je", "so",
    "se", "si", "sem", "sva", "smo", "ste", "bi", "bo", "ne", "ni", "pa", "naj", "le", "mi", "ti", "ga", "jo", "ju",
    "mu", "ji", "nam", "vam", "jim", "me", "te", "nas", "vas", "jih", "ki", "ko", "kot", "če", "ker", "ter", "med", "pod", "nad", "pred",
    "čez", "brez", "proti", "zaradi",
];

/// Character-level stress tagger (data pack file `sl_stress.g2p`, G2PT container, trained on accented forms of
/// the pack's lemmas): the encoder trunk of `tagger.rs` over the letters with one logit per letter; the stressed
/// syllable is the nucleus whose first letter has the largest logit.
struct StressNet {
    vocab: HashMap<char, usize>,
    emb: Vec<f32>,
    enc: Encoder,
    out: Lin,
    d: usize,
    max_len: usize,
}

impl StressNet {
    fn open(path: &std::path::Path) -> Option<StressNet> {
        let bytes = std::fs::read(path).ok()?;
        let (hv, mut bag) = load_g2pt(&bytes).ok()?;
        if hv.get("kind")?.as_str()? != "stress" {
            return None;
        }
        let c = hv.get("config")?;
        let g = |k: &str| c.get(k).and_then(|v| v.as_u64()).map(|v| v as usize);
        let (d, heads, layers, ff, max_len) = (g("d")?, g("heads")?, g("layers")?, g("ff")?, g("max_len")?);
        if d == 0 || heads == 0 || d % heads != 0 || max_len == 0 {
            return None;
        }
        let vocab: HashMap<char, usize> =
            hv.get("vocab")?.as_object()?.iter().filter_map(|(k, v)| Some((k.chars().next()?, v.as_u64()? as usize))).collect();
        let emb = bag.tensor("emb.weight").ok()?;
        if emb.len() % d != 0 || vocab.values().any(|&i| (i + 1) * d > emb.len()) {
            return None;
        }
        let enc = Encoder::from_bag(&mut bag, d, heads, layers, ff).ok()?;
        let out = bag.lin("out").ok()?;
        if out.out_dim() != 1 {
            return None;
        }
        Some(StressNet { vocab, emb, enc, out, d, max_len })
    }

    /// Index (among the nuclei, `nuc` = char position of each nucleus) of the stressed syllable.
    fn predict(&self, chars: &[char], nuc: &[usize]) -> Option<usize> {
        let l = chars.len().min(self.max_len);
        if l == 0 {
            return None;
        }
        let d = self.d;
        let mut x = vec![0f32; l * d];
        for (p, ch) in chars.iter().take(l).enumerate() {
            let id = self.vocab.get(ch).copied().unwrap_or(1);
            x[p * d..(p + 1) * d].copy_from_slice(&self.emb[id * d..(id + 1) * d]);
        }
        self.enc.add_pos(&mut x, l);
        let h = self.enc.run(x, l);
        let mut logits = vec![0f32; l];
        self.out.apply(&h, l, &mut logits);
        let mut best: Option<(usize, f32)> = None;
        for (k, &p) in nuc.iter().enumerate() {
            if p < l && best.is_none_or(|b| logits[p] > b.1) {
                best = Some((k, logits[p]));
            }
        }
        best.map(|b| b.0)
    }
}

struct Res {
    lex: Option<Lexicon>,
    tag: Option<StressNet>,
    sfx: HashMap<String, usize>,
    vq: HashMap<String, String>,
}
static RES: OnceLock<Res> = OnceLock::new();

fn res() -> &'static Res {
    RES.get_or_init(|| {
        let dir = crate::data_dir();
        let lex = dir.as_ref().map(|d| d.join("sl.lex")).filter(|p| p.exists()).and_then(|p| Lexicon::open(&p).ok());
        let mut sfx = HashMap::new();
        let mut vq = HashMap::new();
        if let Some(p) = dir.as_ref().map(|d| d.join("sl.sfx")).filter(|p| p.exists()) {
            if let Ok(t) = std::fs::read_to_string(p) {
                for l in t.lines() {
                    let mut f = l.split('\t');
                    if let (Some(s), Some(n)) = (f.next(), f.next()) {
                        if let Ok(n) = n.parse() {
                            sfx.insert(s.to_string(), n);
                        }
                    }
                }
            }
        }
        if let Some(p) = dir.map(|d| d.join("sl.vq")).filter(|p| p.exists()) {
            if let Ok(t) = std::fs::read_to_string(p) {
                for l in t.lines() {
                    if let Some((k, v)) = l.split_once('\t') {
                        vq.insert(k.to_string(), v.to_string());
                    }
                }
            }
        }
        let tag = crate::data_dir().map(|d| d.join("sl_stress.g2p")).filter(|p| p.exists()).and_then(|p| StressNet::open(&p));
        Res { lex, tag, sfx, vq }
    })
}

#[derive(Clone, Copy, PartialEq)]
enum K {
    V,
    Son,
    Obs,
}

struct Seg {
    ph: String,
    k: K,
}

fn voiced_of(p: &str) -> &'static str {
    match p {
        "p" => "b", "t" => "d", "k" => "ɡ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "ts" => "dz", "tʃ" => "dʒ", "x" => "ɡ",
        _ => "",
    }
}

fn voiceless_of(p: &str) -> &'static str {
    match p {
        "b" => "p", "d" => "t", "ɡ" => "k", "v" => "f", "z" => "s", "ʒ" => "ʃ", "dz" => "ts", "dʒ" => "tʃ",
        _ => "",
    }
}

fn is_v(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// `r` between consonants (or at a word edge next to one) is a syllable nucleus.
fn syllabic_r(c: &[char], i: usize) -> bool {
    c[i] == 'r' && (i == 0 || !is_v(c[i - 1])) && (i + 1 == c.len() || !is_v(c[i + 1]))
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    if let Some(r) = crate::loans::respell("sl", &lw) {
        let (before, after) = r.split_once('\u{301}').unwrap_or((&r, ""));
        let c: Vec<char> = before.chars().chain(after.chars()).collect();
        let ph = render(&c, false, nuclei(&c).iter().position(|&i| i + 1 == before.chars().count()));
        return if r.ends_with('l') { ph.replace("u̯", "l") } else { ph };
    }
    let c: Vec<char> = lw.chars().filter(|c| c.is_alphabetic()).collect();
    if c.is_empty() {
        return String::new();
    }
    let plain: String = c.iter().collect();
    let r = res();
    let clitic = UNSTRESSED.contains(&plain.as_str());
    if !clitic {
        if let Some(l) = &r.lex {
            if let Some(v) = l.get(&plain) {
                return ol_glide(&c, v.split('\t').next().unwrap_or(v));
            }
        }
    }
    render(&c, clitic, None)
}

fn vowel_sym(c: &[char], i: usize, stressed: bool, fin: bool) -> String {
    let ch = c[i];
    let r = res();
    let nx: String = c[i + 1..].iter().take(2).collect();
    let nx1: String = nx.chars().take(1).collect();
    let (s, f) = (stressed as u8, fin as u8);
    for key in [format!("{ch}|{s}|{f}|{nx}"), format!("{ch}|{s}|{f}|{nx1}"), format!("{ch}|{s}|{f}"), format!("{ch}|{s}")] {
        if let Some(v) = r.vq.get(&key) {
            return v.clone();
        }
    }
    match ch {
        'e' if fleeting_e(c, i) && (!stressed && fin && i > 1 || c.len() == 3) => "ə".into(),
        'e' => "ɛ".into(),
        'o' => "ɔ".into(),
        x => x.to_string(),
    }
}

/// Loans whose final `l` stays a lateral (the native -l of participles and adjectives is `u̯`).
const FINAL_L_LOANS: &[&str] = &[
    "april", "profil", "stil", "mobil", "avtomobil", "krokodil", "fosil", "azil", "tekstil", "civil", "model", "motel",
    "hostel", "kartel", "pastel", "tunel", "panel", "karamel", "pavel", "karel", "festival", "rival", "kanal", "signal", "kristal",
    "žal", "val", "šal", "spol", "metal", "portal", "skandal", "admiral", "interval", "karneval", "angel",
    "kabel", "bokal", "šakal", "vokal", "lokal", "pedal", "gol", "klorofil", "emil", "ciril", "nil", "ahil", "nepal",
    "senegal", "aristotel", "predal", "triangel", "skalpel", "arhangel", ];

/// Word-final `l` after a vowel (or a syllabic `r`) is the glide `u̯` in the l-participle (bil, rekel, delal, umrl),
/// in adjectives (cel, vesel) and in most native nouns (misel, žival, pol); loans keep `l` (hotel and moral are left to
/// the participles of hoteti and morati, which are far more frequent than the nouns). Suffixes of learned loans (-ial -ual -eal
/// -ital -ntal -anal -inal -onal -rnal -eral, names in -ail -ael -iel) and polysyllables in -ol (alkohol, simbol) keep `l`;
/// so does -ul (Istanbul).
/// `ol` before a consonant in the roots that had a syllabic l (volk, dolg, poln, solza, jabolko) is said ou̯; loans and names
/// keep the l (polka, alkohol, golf, Stockholm).
const OL_ROOTS: &[&str] = &[
    "bolh", "bolnik", "bolniš", "čoln", "dolb", "dolg", "dolž", "golk", "golt", "kolc", "molč", "molk", "molst", "molz", "poldan", "poldne", "polh", "poln", "polt", "polz", "polž",
    "solz", "tolč", "tolk", "tolst", "volč", "volk", "voln", "žolč", "žoln", "žolt",
];

/// The l of the nouns in -lec before their endings (igralca, bralci, palca), of -lstvo (prebivalstvo) and of women named after what they do
/// (igralka, bralka) is u̯: Slovenski pravopis, fran.si, igralec -lca [u̯c], prebivalstvo [u̯s], igralka [u̯k]. Things in -lka keep l (številka, svetilka).
fn agent_l(c: &[char], i: usize) -> bool {
    if i < 2 || !matches!(c[i - 1], 'a' | 'e' | 'i' | 'o') || i + 2 >= c.len() {
        return false;
    }
    const WOMEN: &[&str] = &["igral", "gledal", "bral", "prebival", "tkal", "moril"];
    match c[i + 1] {
        // the endings of a noun: igralca, igralcev, igralcih, igralčevo has no c; not Malcolm
        'c' => matches!(c[i + 2..].iter().collect::<String>().as_str(), "a" | "e" | "i" | "u" | "ev" | "em" | "ema" | "ih"),
        's' => c[i - 1] == 'a' && c[i + 2..].starts_with(&['t', 'v']),
        'k' if is_v(c[i + 2]) => {
            let stem: String = c[..=i].iter().collect();
            WOMEN.iter().any(|w| stem.ends_with(w))
        }
        _ => false,
    }
}

fn old_syllabic_l(c: &[char], i: usize) -> bool {
    if agent_l(c, i) {
        return true;
    }
    if i < 2 || c[i - 1] != 'o' {
        return false;
    }
    // spol, spolni: another root
    if i > 2 && c[i - 3..i] == ['s', 'p', 'o'] {
        return false;
    }
    // pol- half: polfinale [pou̯finale], polkrog; each of these is so in SSKJ or eSSKJ (fran.si)
    const HALF: &[&str] = &["brat", "sestr", "glas", "final", "krog", "krož", "čas", "mesec", "mer", "mrak", "prevod", "proizvod", "letn", "zavest", "stolet", "drug", "krven", "gol"];
    let second: String = c[i + 1..].iter().collect();
    if i == 2 && c[0] == 'p' && HALF.iter().any(|s| second.starts_with(s)) {
        return true;
    }
    let from: String = c[i - 2..].iter().collect();
    let jabolk: String = c[i.saturating_sub(4)..].iter().collect();
    !from.starts_with("molka") && OL_ROOTS.iter().any(|r| from.starts_with(r)) || jabolk.starts_with("jabolk") || jabolk.starts_with("jabolč")
}

/// A reading of the lexicon, which writes the l of dolg, poln, volk as it is spelled, with the glide.
fn ol_glide(c: &[char], ipa: &str) -> String {
    if (0..c.len()).any(|i| c[i] == 'l' && agent_l(c, i)) {
        return ["lts", "lst", "lk"].iter().fold(ipa.to_string(), |s, x| s.replace(x, &format!("u̯{}", &x[1..])));
    }
    if !(0..c.len()).any(|i| c[i] == 'l' && old_syllabic_l(c, i)) {
        return ipa.to_string();
    }
    let mut out = String::new();
    let mut rest = ipa;
    while let Some(at) = rest.find('l') {
        let (head, tail) = (&rest[..at], &rest[at + 1..]);
        let before_consonant = !tail.starts_with(['a', 'ɛ', 'e', 'i', 'ɔ', 'o', 'u', 'ə', 'j', 'ˈ']) && !tail.is_empty();
        match head.strip_suffix("ɔː").map(|h| (h, "oːu̯")).or_else(|| head.strip_suffix('ɔ').map(|h| (h, "ɔu̯"))) {
            Some((h, glide)) if before_consonant => out.extend([h, glide]),
            _ => out.extend([head, "l"]),
        }
        rest = tail;
    }
    out + rest
}

fn final_l_glide(c: &[char]) -> bool {
    let n = c.len();
    if n < 2 || !(is_v(c[n - 2]) || syllabic_r(c, n - 2)) || c[n - 2] == 'u' {
        return false;
    }
    let w: String = c.iter().collect();
    if FINAL_L_LOANS.contains(&w.as_str()) {
        return false;
    }
    const LOAN_SFX: &[&str] = &["ial", "ual", "eal", "ail", "ital", "ntal", "anal", "inal", "onal", "rnal", "eral", "ael", "iel"];
    if LOAN_SFX.iter().any(|s| w.ends_with(s)) {
        return false;
    }
    if c[n - 2] == 'o' && c.iter().filter(|&&x| is_v(x)).count() > 1 {
        return false;
    }
    true
}

/// Letter positions of the syllable nuclei.
fn nuclei(c: &[char]) -> Vec<usize> {
    (0..c.len()).filter(|&i| is_v(c[i]) || syllabic_r(c, i)).collect()
}

/// Stress without the data pack, by `data/sl_stress.txt`.
fn no_pack_stress(c: &[char], n: usize) -> usize {
    static T: OnceLock<Accents> = OnceLock::new();
    let t = T.get_or_init(|| Accents::parse(include_str!("../data/sl_stress.txt"), nuclei));
    let w: String = c.iter().collect();
    t.word(&w).filter(|&i| i < n).or_else(|| t.suffix(&w, n)).unwrap_or(n - 2)
}

/// An e before the last consonant that falls out in the other forms is a schwa: konec, torek, pomemben, socializem.
fn fleeting_e(c: &[char], i: usize) -> bool {
    let w: String = c.iter().collect();
    match (&w[w.len() - c[i..].iter().map(|x| x.len_utf8()).sum::<usize>()..], c[i.max(1) - 1]) {
        _ if c.len() == 3 => matches!(w.as_str(), "sem" | "pes" | "ves"),
        _ if matches!(w.as_str(), "mesec" | "človek") => false,
        _ if matches!(w.as_str(), "danes" | "sedem" | "osem") => true,
        ("ec" | "ek", _) | ("em", 'z') | ("ev", 't') => true,
        ("en", b) => matches!(b, 'b' | 'd' | 'l' | 'p' | 'r' | 's' | 't' | 'v' | 'z' | 'č'),
        ("er", b) => matches!(b, 'b' | 'd' | 't'),
        _ => false,
    }
}

/// `at`: the stressed vowel of the word where it is known.
fn render(c: &[char], clitic: bool, at: Option<usize>) -> String {
    let n = c.len();
    let nuc = nuclei(c);
    let nv = nuc.len();
    let r = res();
    let st = if clitic || nv == 0 {
        None
    } else if at.is_some() {
        at
    } else if nv == 1 {
        Some(0)
    } else {
        let mut g = if r.tag.is_none() && r.sfx.is_empty() { no_pack_stress(c, nv) } else { nv - 2 };
        let tagged = r.tag.as_ref().and_then(|t| t.predict(c, &nuc)).filter(|&i| i < nv);
        if let Some(i) = tagged {
            g = i;
        }
        for k in (1..=8.min(n)).rev() {
            if tagged.is_some() {
                break;
            }
            let suf: String = c[n - k..].iter().collect();
            if let Some(&fe) = r.sfx.get(&suf) {
                if fe < nv {
                    g = nv - 1 - fe;
                    break;
                }
            }
        }
        Some(g)
    };
    let mut segs: Vec<Seg> = Vec::new();
    let mut stressed_seg = None;
    let mut vi = 0usize;
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let nx = c.get(i + 1).copied();
        if is_v(ch) || syllabic_r(c, i) {
            let stressed = st == Some(vi);
            if stressed {
                stressed_seg = Some(segs.len());
            }
            if ch == 'r' {
                segs.push(Seg { ph: "ə".into(), k: K::V });
                segs.push(Seg { ph: "r".into(), k: K::Son });
            } else {
                segs.push(Seg { ph: vowel_sym(c, i, stressed, vi + 1 == nv), k: K::V });
            }
            vi += 1;
            i += 1;
            continue;
        }
        let cons_next = nx.is_some_and(|x| !is_v(x));
        let (ph, k, adv): (&str, K, usize) = match ch {
            'b' => ("b", K::Obs, 1),
            'c' => ("ts", K::Obs, 1),
            'č' => ("tʃ", K::Obs, 1),
            'ć' => ("tʃ", K::Obs, 1),
            'd' => if nx == Some('ž') { ("dʒ", K::Obs, 2) } else { ("d", K::Obs, 1) },
            'đ' => ("dʒ", K::Obs, 1),
            'f' => ("f", K::Obs, 1),
            'g' => ("ɡ", K::Obs, 1),
            'h' => ("x", K::Obs, 1),
            // lj / nj before a consonant or at the end are plain l / n (kralj, Kranj, Kostanjšek)
            'j' if i > 0 && matches!(c[i - 1], 'l' | 'n') && (nx.is_none() || cons_next) => ("", K::Son, 1),
            'j' => ("j", K::Son, 1),
            'k' => ("k", K::Obs, 1),
            'l' if nx.is_none() && final_l_glide(c) => ("u̯", K::Son, 1),
            'l' if cons_next && old_syllabic_l(c, i) => ("u̯", K::Son, 1),
            'l' => ("l", K::Son, 1),
            'm' => ("m", K::Son, 1),
            'n' => if matches!(nx, Some('k') | Some('g')) { ("ŋ", K::Son, 1) } else { ("n", K::Son, 1) },
            'p' => ("p", K::Obs, 1),
            'r' => ("r", K::Son, 1),
            's' => ("s", K::Obs, 1),
            'š' => ("ʃ", K::Obs, 1),
            't' => ("t", K::Obs, 1),
            // before the ə of a syllabic r it stands before a vowel: vrh ʋˈərx, vrt, čvrst
            // before j it is not the glide: zdravje, divji, deževje (all 14 such words of the reference)
            'v' if nx == Some('j') => ("ʋ", K::Son, 1),
            'v' => if nx.is_none() || cons_next && !syllabic_r(c, i + 1) { ("u̯", K::Son, 1) } else { ("ʋ", K::Son, 1) },
            'z' => ("z", K::Obs, 1),
            'ž' => ("ʒ", K::Obs, 1),
            'q' => ("k", K::Obs, 1),
            'w' => ("ʋ", K::Son, 1),
            'x' => ("ks", K::Obs, 1),
            'y' => ("i", K::V, 1),
            _ => ("", K::Son, 1),
        };
        if !ph.is_empty() {
            segs.push(Seg { ph: ph.to_string(), k });
        }
        i += adv;
    }
    // voicing: final devoicing and regressive assimilation
    let m = segs.len();
    for j in (0..m).rev() {
        if segs[j].k != K::Obs {
            continue;
        }
        let rep = match segs.get(j + 1) {
            None => voiceless_of(&segs[j].ph),
            Some(nx) if nx.k == K::Obs => {
                if !voiceless_of(&nx.ph).is_empty() {
                    voiced_of(&segs[j].ph)
                } else {
                    voiceless_of(&segs[j].ph)
                }
            }
            _ => "",
        };
        if !rep.is_empty() {
            segs[j].ph = rep.to_string();
        }
    }
    let mut out = String::new();
    for (j, sg) in segs.iter().enumerate() {
        if stressed_seg == Some(j) {
            out.push('ˈ');
        }
        out.push_str(&sg.ph);
    }
    out
}

pub fn join(outs: &mut [Out]) {
    crate::voicing(outs, &["z", "s", "iz", "od", "pod", "nad", "pred", "brez", "ob", "čez", "k"], true);
}

const ONES: [&str; 20] = [
    "nič", "ena", "dva", "tri", "štiri", "pet", "šest", "sedem", "osem", "devet", "deset", "enajst", "dvanajst",
    "trinajst", "štirinajst", "petnajst", "šestnajst", "sedemnajst", "osemnajst", "devetnajst",
];
const TENS: [&str; 10] = ["", "", "dvajset", "trideset", "štirideset", "petdeset", "šestdeset", "sedemdeset", "osemdeset", "devetdeset"];
const HUND: [&str; 10] = ["", "sto", "dvesto", "tristo", "štiristo", "petsto", "šeststo", "sedemsto", "osemsto", "devetsto"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    if h > 0 {
        out.push(HUND[h].to_string());
    }
    if r >= 20 {
        if r % 10 > 0 {
            // enaindvajset, triindvajset
            out.push(format!("{}in{}", ONES[r % 10], TENS[r / 10]));
        } else {
            out.push(TENS[r / 10].to_string());
        }
    } else if r > 0 || h == 0 {
        out.push(ONES[r].to_string());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d.to_digit(10).unwrap() as usize].to_string()).collect();
    }
    let mut rest = n;
    for (div, one, two, few, many) in [
        (1_000_000_000u128, "milijarda", "milijardi", "milijarde", "milijard"),
        (1_000_000, "milijon", "milijona", "milijone", "milijonov"),
    ] {
        let g = rest / div;
        if g > 0 {
            if g == 1 {
                out.push(format!("ena {one}").replace("ena milijon", "en milijon"));
            } else {
                below_1000(g, &mut out);
                // dve milijardi, dva milijona
                if g % 100 == 2 && one == "milijarda" {
                    out.pop();
                    out.push("dve".into());
                }
                out.push(if g % 100 == 2 { two } else if (3..=4).contains(&(g % 100)) { few } else { many }.to_string());
            }
            rest %= div;
        }
    }
    let t = rest / 1000;
    if t > 0 {
        if t == 1 {
            out.push("tisoč".to_string());
        } else {
            below_1000(t, &mut out);
            out.push("tisoč".to_string());
        }
        rest %= 1000;
    }
    if rest > 0 || n == 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "odstotkov",
        '$' => "dolarjev",
        '€' => "evrov",
        '£' => "funtov",
        '&' => "in",
        '+' => "plus",
        '@' => "afna",
        '°' => "stopinj",
        '=' => "je enako",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Sl)
    }

    #[test]
    fn final_l() {
        for w in ["bil", "rekel", "žival", "moral", "hotel"] {
            assert!(p(w).ends_with("u̯"), "{w}: {}", p(w));
        }
        for w in ["žal", "val", "spol", "metal", "skandal", "interval", "karneval", "angel", "kabel", "gol", "klorofil", "Emil", "Nepal", "Aristotel", "festival", "rival"] {
            assert!(p(w).ends_with('l'), "{w}: {}", p(w));
        }
    }

    #[test]
    fn rules_without_pack() {
        for (w, e) in [("čaj", "tʃˈaj"), ("hiša", "xˈiʃa"), ("v", "u̯"), ("vlak", "u̯lˈak"), ("trg", "tˈərk"),
            // two-syllable endings and -nica keep the stem's stress
            ("lepimi", "lˈɛpimi"), ("ženami", "ʒˈɛnami"), ("zelenega", "zɛlˈɛnɛɡa"), ("knjižnica", "knjˈiʒnitsa"),
            ("sistemu", "sistˈɛmu"), ("dosega", "dɔsˈɛɡa")] {
            assert_eq!(p(w).replace('ʧ', "tʃ"), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(crate::num::cardinal(2025, Lang::Sl).join(" "), "dva tisoč petindvajset");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
