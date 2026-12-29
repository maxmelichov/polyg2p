//! Malay (Malaysia/Brunei/Singapore, standard `baku`) grapheme-to-phoneme.
//!
//! The Malay and Indonesian spellings agree to the letter for the sounds and for the one real ambiguity
//! (`e` pepet / taling), so the word reading is [`crate::id::word`]. Shared with it:
//! `ɛ ə`, `aɪ aʊ`, `ŋ ɲ x`, `tʃ dʒ`, penultimate stress (`ˈ` before the vowel of the penultimate
//! syllable, or the last when the penult has schwa).
//!
//! The end of a word is that of Johor-Riau Malay, the usual speech of Malaysia and Singapore: open `a` is `ə` (`bahasa`
//! bahˈasə), `k` after a vowel is `ʔ` (`anak` ˈanaʔ). The number words and symbol names are Malay
//! (`sifar`, `lapan`, `seratus`, `peratus`), not Indonesian.
//!
//! The e/ə choice has a rule and a table of its own (`STEMS`) before those of Indonesian.
//!
//! Not modelled: the silent final r of Johor-Riau, borrowed Arabic `q`/`kh` details.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "perpuluhan";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ei", "bi", "si", "di", "i", "ɛf", "dʒi", "eitʃ", "ai", "dʒei", "kei", "ɛl", "ɛm", "ɛn", "o", "pi", "kju", "ar", "ɛs", "ti", "ju", "vi",
    "dabəlju", "ɛks", "wai", "zɛd",
]);

/// Malay stems whose e the rules or the Indonesian table get wrong, as `E_TABLE` in id.rs. Sorted.
const STEMS: crate::id::Stems = &[
    ("=endah", "e"), ("=kewangan", "ə"), ("=serang", "ə"), ("=teras", "ə"), ("antelop", "ə"), ("beca", "e"), ("bentong", "ə"), ("betong", "ə"),
    ("bolasepak", "e"), ("canselor", "ə"), ("cereka", "əe"), ("cerpen", "əe"), ("dekad", "e"), ("ehwal", "e"), ("elak", "e"), ("elemen", "eəe"),
    ("elus", "ə"), ("empayar", "e"), ("engkaulah", "ə"), ("enjin", "e"), ("eram", "ə"), ("esah", "ə"), ("esak", "ə"), ("gabenor", "ə"), ("hela", "e"),
    ("helah", "e"), ("hemah", "e"), ("hemat", "e"), ("herba", "e"), ("jeda", "e"), ("jerteh", "əe"), ("justeru", "ə"), ("kamera", "e"),
    ("kaunselor", "ə"), ("kepong", "ə"), ("kerteh", "əe"), ("kesan", "ə"), ("khemah", "e"), ("kolesom", "ə"), ("kompeten", "əe"), ("kontena", "e"),
    ("leceh", "ee"), ("leka", "e"), ("lepak", "e"), ("melodi", "e"), ("memesan", "əə"), ("mengendah", "əe"), ("menyemak", "əe"), ("menyewa", "əe"),
    ("merbok", "ə"), ("mesin", "e"), ("mesti", "ə"), ("nescaya", "ə"), ("pandemik", "e"), ("peha", "e"), ("pemesan", "əə"), ("penyemak", "əe"),
    ("penyewa", "əe"), ("peta", "ə"), ("reda", "e"), ("regu", "e"), ("sedekah", "əe"), ("selebriti", "ee"), ("semak", "e"), ("sepak", "e"),
    ("seremban", "əə"), ("seri", "ə"), ("setem", "əe"), ("tekak", "ə"), ("tekan", "ə"), ("temenggong", "əə"), ("temerloh", "əə"),
];

pub fn word(lw: &str) -> String {
    if lw == "umno" {
        return "ˈamno".into();
    }
    let lw = if lw == "no" { "nombor" } else { lw };
    // gh is a fricative in Malay (baligh, loghat; Indonesian has a stop)
    let w = crate::id::word_with(lw, STEMS);
    let w = if lw.replace("ngh", "").contains("gh") { w.replacen('ɡ', "ɣ", 1) } else { w };
    w.split(' ').map(ending).collect::<Vec<_>>().join(" ")
}

/// The end of a word: kita kˈitə, kena kənˈə, anak ˈanaʔ (ya jˈa and bank bˈaŋk stay).
fn ending(p: &str) -> String {
    match p.strip_suffix('a') {
        Some(s) if !s.ends_with('ˈ') || s.contains('ə') => return format!("{s}ə"),
        _ => {}
    }
    match p.strip_suffix('k') {
        Some(s) if s.ends_with(['a', 'ɛ', 'ə', 'i', 'o', 'ɔ', 'u', 'ɪ', 'ʊ']) => format!("{s}ʔ"),
        _ => p.into(),
    }
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sifar", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "lapan", "sembilan"];

fn below_100(n: u128, out: &mut Vec<String>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match (t, u) {
        (0, u) => out.push(ONES[u].into()),
        (1, 0) => out.push("sepuluh".into()),
        (1, 1) => out.push("sebelas".into()),
        (1, u) => {
            out.push(ONES[u].into());
            out.push("belas".into());
        }
        (t, u) => {
            out.push(ONES[t].into());
            out.push("puluh".into());
            if u > 0 {
                out.push(ONES[u].into());
            }
        }
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h == 1 {
        out.push("seratus".into());
    } else if h > 1 {
        out.push(ONES[h].into());
        out.push("ratus".into());
    }
    if r > 0 {
        below_100(r, out);
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sifar".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, one, name) in [(n / 1_000_000_000, "sebilion", "bilion"), ((n / 1_000_000) % 1000, "sejuta", "juta"), ((n / 1000) % 1000, "seribu", "ribu")] {
        if v == 1 {
            out.push(one.into());
        } else if v > 1 {
            below_1000(v, &mut out);
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "peratus",
        '$' => "dolar",
        '€' => "euro",
        '£' => "paun sterling",
        '&' => "dan",
        '+' => "campur",
        '@' => "at",
        '°' => "darjah",
        '=' => "sama dengan",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn words_follow_indonesian_with_malay_differences() {
        for (w, p) in [
            ("selamat", "səlˈamat"),
            ("syarikat", "ʃarˈikat"),
            ("bahasa", "bahˈasə"),
            ("anak", "ˈanaʔ"),
            ("anak-anak", "ˈanaʔ ˈanaʔ"),
            ("ya", "jˈa"),
            ("bank", "bˈaŋk"),
            ("kena", "kənˈə"),
            ("khabar", "xˈabar"),
            ("melayu", "məlˈaju"),
            ("sekolah", "səkˈolah"),
            ("menyanyi", "məɲˈaɲi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn table_sorted() {
        assert!(super::STEMS.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "sifar"), (8, "lapan"), (11, "sebelas"), (21, "dua puluh satu"), (100, "seratus"), (1000, "seribu"), (2025, "dua ribu dua puluh lima")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
