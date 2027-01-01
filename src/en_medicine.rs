//! Names of medicines in English, for words the lexicon does not have.
//!
//! Generic names are built on fixed endings (-statin, -tinib, -umab): each has one reading and one place for the main
//! stress, so a name made tomorrow is read like the names of today ([`STEMS_TSV`]). What stands before the ending is read
//! letter by letter: these names are spelled as they sound.

use std::collections::HashMap;
use std::sync::OnceLock;

/// ending, reading, vowels before the ending that carry the main stress (empty: the ending carries it)
const STEMS_TSV: &str = include_str!("../data/en_medicine_stems.tsv");

/// name, reading: names whose maker prints the pronunciation on the US label (see NOTICE)
const NAMES_TSV: &str = include_str!("../data/en_medicine_names.tsv");

const VOWELS: &str = "aeiouæɑɔəɛɪʊʌɚᵻɐɜ";

struct Stem {
    end: &'static str,
    ipa: &'static str,
    back: usize,
}

fn stems() -> &'static [Stem] {
    static S: OnceLock<Vec<Stem>> = OnceLock::new();
    S.get_or_init(|| {
        let mut v: Vec<Stem> = STEMS_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut f = l.split('\t');
                Some(Stem { end: f.next()?, ipa: f.next()?, back: f.next().and_then(|b| b.parse().ok()).unwrap_or(0) })
            })
            .collect();
        v.sort_by_key(|s| std::cmp::Reverse(s.end.len()));
        v
    })
}

/// The printed pronunciation of a brand or generic name (lower case).
pub(crate) fn printed(w: &str) -> Option<&'static str> {
    static M: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    M.get_or_init(|| NAMES_TSV.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect()).get(w).copied()
}

fn vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

/// The letters before the ending as (consonants, vowel) pairs, and the consonants left over.
fn syllables(head: &str) -> (Vec<(&str, &str)>, &str) {
    const PAIRS: &[&str] = &["eu", "au", "ou", "oo", "ee", "ai", "ei", "ey", "ay", "oi", "oy"];
    let b = head.as_bytes();
    let (mut out, mut from, mut i) = (Vec::new(), 0, 0);
    while i < b.len() {
        // the u of qu and gua is a consonant
        let glide = b[i] == b'u' && i > 0 && (b[i - 1] == b'q' || b[i - 1] == b'g' && b.get(i + 1) == Some(&b'a'));
        if !vowel(b[i]) || glide || b[i] == b'y' && i == 0 {
            i += 1;
            continue;
        }
        let n = if i + 2 <= b.len() && PAIRS.contains(&&head[i..i + 2]) { 2 } else { 1 };
        out.push((&head[from..i], &head[i..i + n]));
        i += n;
        from = i;
    }
    (out, &head[from..])
}

/// Consonant letters before the letter `next`.
fn consonants(s: &str, initial: bool, next: Option<u8>) -> String {
    const SOUND: &[(&str, &str)] = &[
        ("sch", "sk"), ("tch", "ʧ"), ("ch", "k"), ("sh", "ʃ"), ("ph", "f"), ("th", "θ"), ("rh", "ɹ"), ("qu", "kw"), ("gu", "ɡw"), ("ck", "k"),
        ("j", "ʤ"), ("q", "k"), ("r", "ɹ"), ("y", "j"),
    ];
    let b = s.as_bytes();
    let mut o = String::new();
    let mut i = 0;
    while i < b.len() {
        let n = b.get(i + 1).copied().or(next);
        let soft = matches!(n, Some(b'e' | b'i' | b'y'));
        if i > 0 && b[i] == b[i - 1] && b[i] != b'c' {
            i += 1;
        } else if let Some((a, p)) = SOUND.iter().find(|(a, _)| s[i..].starts_with(a) && (*a != "rh" || i == 0 && initial)) {
            o.push_str(p);
            i += a.len();
        } else {
            match b[i] {
                b'x' if initial && i == 0 => o.push('z'),
                b'x' => o.push_str("ks"),
                b'c' => o.push(if soft { 's' } else { 'k' }),
                b'g' => o.push(if soft { 'ʤ' } else { 'ɡ' }),
                b'n' if matches!(b.get(i + 1), Some(b'k' | b'g')) => o.push('ŋ'),
                c => o.push(c as char),
            }
            i += 1;
        }
    }
    o
}

/// Do these letters after a vowel close its syllable? Not one consonant, nor a stop + l or r.
fn closes(after: &str) -> bool {
    let mut last = None;
    let mut a = after.replace("ph", "f").replace("th", "t").replace("ch", "k");
    a.retain(|c| last.replace(c) != Some(c));
    let b = a.as_bytes();
    b.first() == Some(&b'x') || b.len() >= 2 && !(b.len() == 2 && (b"bcdfgkptv".contains(&b[0]) && b"lr".contains(&b[1]) || a == "qu"))
}

/// The reading of a lower-case word that ends like a generic name, `None` for any other word.
pub(crate) fn generic(w: &str) -> Option<String> {
    if !w.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let s = stems().iter().find(|s| w.ends_with(s.end))?;
    let head = &w[..w.len() - s.end.len()];
    let (sy, rest) = syllables(head);
    let n = sy.len();
    if n == 0 || head.len() < 2 {
        return None;
    }
    // two vowels back in a name that has only one: that one. `n` is the ending itself
    let main = n - s.back.min(n);
    let end_consonants = &s.end[..s.end.bytes().position(vowel).unwrap_or(0)];
    let mut out = consonants(sy[0].0, true, sy[0].1.bytes().next());
    for (k, &(on, v)) in sy.iter().enumerate() {
        let last = k + 1 == n;
        let after = if last { format!("{rest}{end_consonants}") } else { sy[k + 1].0.to_string() };
        // the ending starts its own syllable (myo-statin), but for x
        let closed = if last && rest.is_empty() { s.end.starts_with('x') } else { closes(&after) };
        let r = after.starts_with('r');
        let stressed = k == main || k == 0 && main >= 2;
        let q = match v {
            "eu" | "ou" | "oo" => "uː",
            "au" => "ɔː",
            "ee" => "iː",
            "ai" | "ey" | "ay" => "eɪ",
            "ei" => "aɪ",
            "oi" | "oy" => "ɔɪ",
            // before another vowel
            _ if after.is_empty() => match v {
                "a" => "eɪ",
                "e" => "iː",
                "i" if k == 0 || stressed => "aɪ",
                "i" => "i",
                "o" => "oʊ",
                "u" => "uː",
                _ => "aɪ",
            },
            "a" if r && closed => "ɑː",
            "a" if stressed || closed && k == 0 => "æ",
            "a" if k == 0 && on.is_empty() => "ɐ",
            "a" => "ə",
            "e" | "i" | "u" if r && closed && stressed => "ɜː",
            "e" if stressed => "ɛ",
            "e" if r => "ɚ",
            "e" if k == 0 => if closed { "ɛ" } else { "ᵻ" },
            "e" => "ə",
            "i" if r && closed => "ɚ",
            "i" if !closed && k == 0 && matches!(on, "" | "d" | "tr" | "b" | "n") => "aɪ",
            "i" => "ɪ",
            "o" if r => "ɔː",
            "o" if closed => "ɑː",
            "o" => "oʊ",
            "u" if closed => "ʌ",
            "u" => "uː",
            _ if closed => "ɪ",
            // -yl: doxylamine, acrylamide
            _ if k > 0 && stressed && after == "l" => "ɪ",
            _ if stressed || k == 0 => "aɪ",
            _ => "i",
        };
        // a j before u except after t, d, s, z, n, l, r and other letters made with the tip of the tongue
        if v == "u" && q == "uː" && !after.is_empty() && (k == 0 && on.is_empty() || on.ends_with(['b', 'p', 'f', 'v', 'm', 'k', 'g', 'c', 'h'])) {
            out.push('j');
        }
        if k == main {
            out.push('ˈ');
        } else if stressed {
            out.push('ˌ');
        }
        out.push_str(if matches!(q, "iː" | "uː") && !stressed { q.trim_end_matches('ː') } else { q });
        out.push_str(&if last { consonants(rest, false, s.end.bytes().next()) } else { consonants(sy[k + 1].0, false, sy[k + 1].1.bytes().next()) });
    }
    // no j of -umab after these (-tuzumab, -denosumab)
    out.push_str(if rest.ends_with(['s', 'z', 't', 'd', 'n', 'r', 'x']) { s.ipa.trim_start_matches('j') } else { s.ipa });
    Some(tidy(&out))
}

/// ɚ and ɜː hold their r unless a vowel follows; t between vowels, the second one weak, is the flap.
fn tidy(p: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&p);
    let mut o = String::with_capacity(p.len());
    for (i, &x) in c.iter().enumerate() {
        let next = c.get(i + 1).copied();
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        let coloured = prev == 'ɚ' || prev == 'ː' && i > 1 && c[i - 2] == 'ɜ';
        if x == 'ɹ' && coloured && !next.is_some_and(|n| VOWELS.contains(n) || n == 'ˈ' || n == 'ˌ') {
            continue;
        }
        let flap = x == 't' && (VOWELS.contains(prev) || prev == 'ː' || prev == 'ɹ') && next.is_some_and(|n| "əɪɚᵻiɐ".contains(n));
        o.push(if flap { 'ɾ' } else { x });
    }
    o
}
