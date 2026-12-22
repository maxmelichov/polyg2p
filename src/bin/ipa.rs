//! `ipa <mode>`: the IPA inventory on the command line, one string per line on stdin (`segments` reads nothing).
//!
//! * `normalize`, `espeak`: the normalised string, the string in the espeak vocabulary
//! * `tokenize`: tokens separated by tabs, as `kind:text`
//! * `parse`: class, tab, description, tab, normalised text; or `error`, tab, reason
//! * `unknown`: characters outside the inventory, each with a suggestion after `=`
//! * `segments`: write the enumerated list of `data/ipa/segments.tsv`
use polyg2p::ipa;
use std::io::{self, BufRead, BufWriter, Write};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let mut out = BufWriter::new(io::stdout().lock());
    if mode == "segments" {
        writeln!(out, "segment\tclass\tdescription").unwrap();
        for s in enumerate() {
            let p = ipa::parse(&s).unwrap_or_else(|e| panic!("{s}: {e}"));
            writeln!(out, "{s}\t{}\t{}", p.class.name(), p.describe()).unwrap();
        }
        return;
    }
    if !matches!(mode.as_str(), "normalize" | "espeak" | "tokenize" | "parse" | "unknown") {
        eprintln!("usage: ipa <normalize|espeak|tokenize|parse|unknown|segments>");
        std::process::exit(2)
    }
    for line in io::stdin().lock().split(b'\n') {
        let line = String::from_utf8_lossy(&line.unwrap()).trim_end_matches('\r').to_string();
        let r = match mode.as_str() {
            "normalize" => ipa::normalize(&line),
            "espeak" => ipa::to_espeak_vocab(&line),
            "tokenize" => ipa::tokenize(&line).iter().map(|t| format!("{}:{}", t.kind.name(), t.text)).collect::<Vec<_>>().join("\t"),
            "parse" => match ipa::parse(&line) {
                Ok(p) => format!("{}\t{}\t{}", p.class.name(), p.describe(), p.text),
                Err(e) => format!("error\t{e}"),
            },
            _ => ipa::unknown_symbols(&line).into_iter().map(|(c, s)| format!("{c}={}", s.unwrap_or_default())).collect::<Vec<_>>().join(" "),
        };
        writeln!(out, "{r}").unwrap();
    }
}

/// All ways to pick one item of every set with at most `max` items that are not the first (plain) one.
fn choose(sets: &[&[&'static str]], max: usize) -> Vec<Vec<&'static str>> {
    let mut out = vec![(Vec::new(), 0)];
    for set in sets {
        out = out
            .into_iter()
            .flat_map(|(v, n): (Vec<&'static str>, usize)| {
                set.iter().enumerate().filter_map(move |(i, &x)| {
                    let n = n + usize::from(i > 0);
                    (n <= max).then(|| ([v.clone(), vec![x]].concat(), n))
                })
            })
            .collect();
    }
    out.into_iter().map(|(v, _)| v).collect()
}

const SECOND: &[&str] = &["", "ʷ", "ʲ", "ˠ", "ˤ", "ʲʷ"];
const LONG: &[&str] = &["", "ː"];

/// The enumerated list: letters times the marks that make sense on them. The rules are articulatory (what a coronal,
/// a voiceless stop or a sonorant can combine with); no list of attested segments was read in.
fn enumerate() -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let letters: Vec<&ipa::Symbol> = ipa::symbols()
        .iter()
        .filter(|s| matches!(s.kind, ipa::Kind::Consonant | ipa::Kind::Vowel) && (s.canonical.chars().eq([s.symbol]) || s.symbol == 'ç'))
        .filter(|s| s.status == "current" || "ᶑꞎ𝼈𝼊𝼅𝼆𝼄".contains(s.symbol))
        .collect();
    let has = |s: &ipa::Symbol, w: &str| s.description.split(' ').any(|x| x == w);

    // ---- single consonants
    for s in letters.iter().filter(|s| s.kind == ipa::Kind::Consonant && !has(s, "click")) {
        let voiceless = has(s, "voiceless");
        let stop = has(s, "plosive");
        let sonorant = ["nasal", "approximant", "trill", "tap"].iter().any(|m| has(s, m));
        let place: &[&str] = match s.symbol {
            't' | 'd' | 'n' | 's' | 'z' => &["", "\u{32A}", "\u{33A}", "\u{33B}", "\u{320}", "\u{31F}", "\u{33C}"],
            'l' | 'r' | 'ɾ' | 'ɬ' | 'ɮ' | 'ɹ' | 'ɗ' | 'ɺ' | 'ɫ' => &["", "\u{32A}", "\u{33A}", "\u{33B}", "\u{320}"],
            'θ' | 'ð' => &["", "\u{33C}", "\u{31E}", "\u{320}"],
            'ʃ' | 'ʒ' | 'ʂ' | 'ʐ' | 'ʈ' | 'ɖ' | 'ɳ' | 'ɭ' => &["", "\u{33A}", "\u{33B}"],
            'p' | 'b' => &["", "\u{32A}", "\u{33C}"],
            'm' => &["", "\u{33C}"],
            'k' | 'ɡ' | 'ŋ' | 'x' | 'ɣ' | 'q' | 'ɢ' | 'χ' | 'ʁ' | 'ɰ' => &["", "\u{31F}", "\u{320}"],
            'c' | 'ɟ' | 'ɲ' | 'ç' | 'ʝ' => &["", "\u{31F}", "\u{320}"],
            _ => &[""],
        };
        let height: &[&str] = match s.symbol {
            'β' | 'v' | 'ʝ' | 'ɣ' | 'ʁ' | 'ʕ' | 'ʐ' | 'ʢ' | 'ɦ' => &["", "\u{31E}"],
            'r' | 'ɹ' | 'ɻ' | 'l' | 'ʎ' | 'ʟ' | 'ɭ' | 'j' | 'w' | 'ɽ' | 'ɾ' => &["", "\u{31D}"],
            _ => &[""],
        };
        let phonation: &[&str] = if voiceless { &[""] } else { &["", "\u{325}", "\u{324}", "\u{330}"] };
        let release: &[&str] = match (voiceless, stop, sonorant) {
            _ if has(s, "glottal") => &[""],
            (true, true, _) => &["", "ʰ", "ʼ", "ˀ", "\u{348}", "\u{349}", "\u{31A}", "ⁿ", "ˡ"],
            (true, false, _) => &["", "ʰ", "ʼ", "ˀ", "\u{348}", "\u{349}"],
            (false, true, _) => &["", "ʱ", "ʰ", "ʼ", "ˀ", "\u{348}", "\u{31A}", "ⁿ", "ˡ"],
            (_, _, true) => &["", "ˀ", "ʼ", "ʱ", "ʰ", "\u{348}"],
            _ => &["", "ʱ", "ˀ"],
        };
        let onset: &[&str] = if has(s, "glottal") { &[""] } else if voiceless { &["", "ʰ", "ˀ"] } else { &["", "ʱ", "ˀ"] };
        let nasal: &[&str] = if has(s, "nasal") || stop || has(s, "implosive") { &[""] } else { &["", "\u{303}"] };
        let syllabic: &[&str] = if sonorant || has(s, "fricative") { &["", "\u{329}"] } else { &[""] };
        let short: &[&str] = if has(s, "tap") { &["", "ː"] } else { &["", "ː", "ˑ", "\u{306}"] };
        for v in choose(&[onset, place, height, phonation, nasal, syllabic, release, SECOND, short], 3) {
            let [on, pl, he, ph, na, sy, re, se, le] = v[..] else { continue };
            // secondary articulation before the release, marks on the letter
            let (mark, re) = if re.chars().all(|c| c >= '\u{300}' && c <= '\u{36F}') { (re, "") } else { ("", re) };
            let (breve, le) = if le == "\u{306}" { (le, "") } else { ("", le) };
            // three additions only where languages stack them: secondary articulation with a dental or retracted place,
            // a plain release, or length
            let extra = v.iter().filter(|x| !x.is_empty()).count();
            let rare = !on.is_empty() || !ph.is_empty() || !he.is_empty() || !na.is_empty() || !sy.is_empty() || !breve.is_empty() || !mark.is_empty() || le == "ˑ" || matches!(re, "ⁿ" | "ˡ");
            if (extra == 3 && (rare || se.is_empty() || !matches!(pl, "" | "\u{32A}" | "\u{320}") || !matches!(re, "" | "ʰ" | "ʱ" | "ʼ"))) || (extra == 2 && rare && (se == "ʲʷ" || breve != "" || le == "ˑ" || matches!(re, "ⁿ" | "ˡ")) && !(!ph.is_empty() && breve.is_empty() && le != "ˑ" && !matches!(re, "ⁿ" | "ˡ" | "ʰ"))) {
                continue;
            }
            all.push(format!("{on}{}{pl}{he}{ph}{na}{sy}{mark}{breve}{se}{re}{le}", s.symbol));
        }
    }

    // ---- affricates
    const PAIRS: &[(&str, &str)] = &[
        ("p", "ɸ"), ("b", "β"), ("p", "f"), ("b", "v"), ("p̪", "f"), ("b̪", "v"), ("t", "θ"), ("d", "ð"), ("t̪", "θ"), ("d̪", "ð"),
        ("t", "s"), ("d", "z"), ("t̪", "s̪"), ("d̪", "z̪"), ("t̺", "s̺"), ("d̺", "z̺"), ("t̻", "s̻"), ("d̻", "z̻"), ("t̠", "s̠"), ("d̠", "z̠"),
        ("t", "ʃ"), ("d", "ʒ"), ("t̠", "ʃ"), ("d̠", "ʒ"), ("t̪", "ʃ"), ("d̪", "ʒ"), ("t̻", "ʃ̻"), ("d̻", "ʒ̻"), ("t", "ɕ"), ("d", "ʑ"), ("ȶ", "ɕ"), ("ȡ", "ʑ"),
        ("ʈ", "ʂ"), ("ɖ", "ʐ"), ("t", "ʂ"), ("d", "ʐ"), ("ʈ", "ʂ̻"), ("ɖ", "ʐ̻"), ("ʈ", "ɻ"), ("ɖ", "ɻ"), ("c", "ç"), ("ɟ", "ʝ"), ("k", "x"), ("ɡ", "ɣ"),
        ("k̟", "x̟"), ("ɡ̟", "ɣ̟"), ("q", "χ"), ("ɢ", "ʁ"), ("t", "ɬ"), ("d", "ɮ"), ("t̪", "ɬ̪"), ("d̪", "ɮ̪"), ("t", "l"), ("d", "l"), ("ʈ", "ꞎ"), ("ɖ", "𝼅"),
        ("c", "𝼆"), ("k", "𝼄"), ("ɡ", "ʟ̝"), ("t", "r"), ("d", "r"), ("p", "ʙ"), ("b", "ʙ"), ("ʡ", "ʜ"), ("ʡ", "ʢ"), ("t", "ɹ"), ("d", "ɹ"), ("t", "ɹ̝"), ("d", "ɹ̝"),
    ];
    let mut stops: Vec<(String, &str, bool)> = Vec::new(); // body, nasal onset, voiceless
    for &(a, b) in PAIRS {
        let voiceless = ipa::symbol(a.chars().next().unwrap()).is_some_and(|s| has(s, "voiceless"));
        let release: &[&str] = if voiceless { &["", "ʰ", "ʼ", "ˀ", "\u{348}"] } else { &["", "ʱ", "ʰ", "\u{324}", "\u{325}", "\u{330}", "ˀ"] };
        for v in choose(&[&["", "ʰ", "ˀ"], release, SECOND, LONG], 2) {
            let [on, re, se, le] = v[..] else { continue };
            if on == "ʰ" && !voiceless {
                continue;
            }
            let (mark, re) = if re.chars().all(|c| c >= '\u{300}' && c <= '\u{36F}') { (re, "") } else { ("", re) };
            // a phonation type runs through both halves, tension is written on the closure
            let half = if mark == "\u{348}" { "" } else { mark };
            all.push(format!("{on}{a}{mark}\u{361}{b}{half}{se}{re}{le}"));
            if on.is_empty() && !a.contains(['\u{33A}', '\u{33B}', '\u{31F}']) && v.iter().filter(|x| !x.is_empty()).count() <= 1 {
                stops.push((format!("{a}{mark}\u{361}{b}{half}{se}{re}{le}"), nasal_for(a), voiceless));
            }
        }
    }

    // ---- prenasalized
    for s in letters.iter().filter(|s| ["plosive", "implosive", "fricative", "trill"].iter().any(|m| has(s, m)) && !["glottal", "epiglottal", "pharyngeal"].iter().any(|m| has(s, m))) {
        let voiceless = has(s, "voiceless");
        let c = s.symbol.to_string();
        let place: &[&str] = if matches!(s.symbol, 't' | 'd' | 's' | 'z') { &["", "\u{32A}", "\u{320}"] } else { &[""] };
        let release: &[&str] = if voiceless { &["", "ʰ", "ʼ"] } else { &["", "ʱ", "\u{324}", "\u{330}"] };
        for v in choose(&[place, release, SECOND, LONG], 2) {
            let [pl, re, se, le] = v[..] else { continue };
            let (mark, re) = if re.starts_with(['\u{324}', '\u{330}']) { (re, "") } else { ("", re) };
            stops.push((format!("{c}{pl}{mark}{se}{re}{le}"), nasal_for(&format!("{c}{pl}")), voiceless));
        }
    }
    for (body, nasal, _) in &stops {
        all.push(format!("{nasal}{body}"));
    }
    for (body, nasal, voiceless) in &stops {
        if *voiceless && !body.ends_with('ː') {
            let mut n = nasal.chars();
            let first = n.next().unwrap();
            all.push(format!("{first}\u{325}{}{body}", n.as_str()));
        }
    }

    // ---- two closures at once
    for d in ["k͡p", "ɡ͡b", "ŋ͡m", "ɡ͡ɓ", "ɠ͡ɓ", "t͡p", "d͡b", "n͡m", "q͡p", "q͡ʡ", "x͡f", "ɸ͡h", "t͡k", "p͡k", "ŋ͡mɡ͡b", "ŋ͡mk͡p", "n͡md͡b", "n͡mt͡p"] {
        for v in choose(&[&["", "ʰ", "ʼ", "\u{324}", "\u{325}"], SECOND, LONG], 2) {
            let [re, se, le] = v[..] else { continue };
            let (mark, re) = if re.starts_with(['\u{324}', '\u{325}']) { (re, "") } else { ("", re) };
            all.push(format!("{d}{mark}{se}{re}{le}"));
        }
        all.push(format!("ˀ{d}"));
    }

    // ---- stops with a back fricative or glottal release that is not at their own place
    for a in ["p", "b", "t", "d", "t̪", "d̪", "ʈ", "ɖ", "k", "ɡ", "t͡s", "d͡z", "t͡ʃ", "d͡ʒ", "t̠͡ʃ", "d̠͡ʒ", "t͡ɬ"] {
        for b in ["x", "χ", "ɣ", "ʁ", "h", "ɦ", "ʔ", "ħ", "ʕ"] {
            for re in ["", "ʼ", "ʷ"] {
                if !(re == "ʼ" && matches!(b, "ɣ" | "ʁ" | "h" | "ɦ" | "ʔ" | "ʕ")) && !(a == "k" && b == "x") && !(a == "ɡ" && b == "ɣ") {
                    all.push(format!("{a}\u{361}{b}{re}"));
                }
            }
        }
    }

    // ---- clicks
    for c in ["ʘ", "ǀ", "ǃ", "ǂ", "ǁ", "𝼊"] {
        for front in ["", "k", "ɡ", "ŋ", "ŋ\u{325}", "q", "ɢ", "ɴ", "ɡ\u{324}", "ŋ\u{324}", "ŋ\u{330}", "ʔŋ", "ŋɡ", "ɴɢ"] {
            for rel in ["", "ʰ", "ʱ", "ʼ", "ˀ", "ʷ", "ʰʷ", "x", "χ", "xʼ", "χʼ", "xʷ", "kxʼ", "qχʼ", "ʔ", "h", "ɦ", "ʔʷ", "q", "qʰ", "qʼ", "ɢ", "ː"] {
                let tie = if front.is_empty() { "" } else { "\u{361}" };
                let f: String = front.chars().flat_map(|c| if matches!(c, 'ɡ' | 'ɢ' | 'ŋ') && front.len() > 2 && !front.starts_with(c) { vec!['\u{361}', c] } else { vec![c] }).collect();
                let r: String = rel.chars().flat_map(|c| if c.is_ascii_alphabetic() || matches!(c, 'χ' | 'ʔ' | 'ɦ' | 'ɢ') { vec!['\u{361}', c] } else { vec![c] }).collect();
                all.push(format!("{f}{tie}{c}{r}"));
            }
        }
    }

    // ---- vowels
    const QUALITY: &[&str] = &["", "\u{31D}", "\u{31E}", "\u{31F}", "\u{320}", "\u{308}", "\u{33D}", "\u{318}", "\u{319}", "\u{339}", "\u{31C}"];
    let vowels: Vec<char> = letters.iter().filter(|s| s.kind == ipa::Kind::Vowel).map(|s| s.symbol).collect();
    for &c in &vowels {
        for v in choose(&[QUALITY, &["", "\u{325}", "\u{324}", "\u{330}"], &["", "\u{303}"], &["", "\u{32F}"], &["", "˞"], &["", "ˤ", "ˠ", "ʲ", "ʷ", "ˀ"], &["", "ː", "ˑ", "\u{306}"]], 3) {
            let [q, ph, na, ns, rh, se, le] = v[..] else { continue };
            let extra = v.iter().filter(|x| !x.is_empty()).count();
            if (extra == 3 && (na.is_empty() || le != "ː")) || (!rh.is_empty() && matches!(c, 'ɚ' | 'ɝ' | 'ə' | 'ɜ')) || (!ns.is_empty() && !le.is_empty()) || (extra > 1 && matches!(se, "ˠ" | "ʲ" | "ʷ")) {
                continue;
            }
            let (breve, le) = if le == "\u{306}" { (le, "") } else { ("", le) };
            all.push(format!("{c}{q}{ph}{na}{ns}{breve}{rh}{se}{le}"));
        }
    }
    let plain: Vec<char> = vowels.iter().copied().filter(|c| !"ɚɝɶɞɘ".contains(*c)).collect();
    for &a in &plain {
        for &b in &plain {
            if a != b {
                for m in ["", "\u{303}", "\u{324}", "\u{330}"] {
                    all.push(format!("{a}{m}{b}{m}\u{32F}"));
                }
                all.push(format!("{a}ː{b}\u{32F}"));
                if "iyuɯɨʉɪʊeo".contains(a) {
                    all.push(format!("{a}\u{32F}{b}ː"));
                }
            }
        }
    }
    for a in ["i", "y", "u", "ɯ", "ɨ", "e", "o"] {
        for &b in &plain {
            for c in ["i", "u", "ɯ", "y", "ə", "e", "o", "a"] {
                if a.chars().next() != Some(b) && c.chars().next() != Some(b) {
                    all.push(format!("{a}\u{32F}{b}{c}\u{32F}"));
                }
            }
        }
    }

    // ---- tones: level, and contours of two and three points
    let t = ["˥", "˦", "˧", "˨", "˩"];
    for a in t {
        all.push(a.into());
        for b in t {
            all.push(format!("{a}{b}"));
            all.extend(t.iter().filter(|&&c| !(a == b && b == c)).map(|c| format!("{a}{b}{c}")));
        }
    }

    let mut seen = std::collections::HashSet::new();
    all.into_iter().map(|s| ipa::normalize(&s)).filter(|s| seen.insert(s.clone())).collect()
}

/// The raised nasal made at the place of a stop or fricative.
fn nasal_for(c: &str) -> &'static str {
    let d = ipa::symbol(c.chars().next().unwrap()).map_or("", |s| s.description);
    match () {
        _ if c.contains('\u{32A}') && (c.starts_with('p') || c.starts_with('b')) => "ᶬ",
        _ if c.contains('\u{32A}') => "ⁿ\u{32A}",
        _ if c.contains('\u{320}') => "ⁿ\u{320}",
        _ if d.contains("bilabial") => "ᵐ",
        _ if d.contains("labiodental") => "ᶬ",
        _ if d.contains("labial") => "ᵑᵐ",
        _ if d.contains("retroflex") => "ᶯ",
        _ if d.contains("palatal") => "ᶮ",
        _ if d.contains("velar") => "ᵑ",
        _ if d.contains("uvular") => "ᶰ",
        _ => "ⁿ",
    }
}
