//! Georgian grapheme-to-phoneme: Mkhedruli to IPA. Rules only, no lexicon.
//!
//! The script is phonemic, one letter one phoneme. Notation follows espeak-ng's `ka` voice, which is
//! what a model trained on espeak text expects: aspirated `kʰ tʰ pʰ tsʰ` (ქ თ ფ ც), the ejectives
//! written plain (`k t p ts`: კ ტ პ წ), `q` for ყ, `x` for ხ, `ɣ` for ღ, `tʃ` for ჩ, `c` for ჭ, `r` for
//! რ, `dz dʒ` for ძ ჯ.
//!
//! Stress is espeak's placement (Georgian has none to speak of): `ˈ` before the vowel of the first
//! syllable, `ˌ` before the vowel of every odd syllable from the third on, never on the last
//! (`სა-ქარ-თვე-ლო` sˈakʰartʰvˌelo, a 3 or 5 syllable word only gets it on the 1st and 3rd).
//!
//! Three allophonic changes are made although espeak does not (all in the Wiktionary data and heard in
//! speech): word-final `b d ɡ` are `pʰ tʰ kʰ`, ვ before a voiceless obstruent is `f`, ნ before გ ქ კ is
//! `ŋ`. The devoiced `ɡ̊ b̥`, labialised consonants before ვ and dark `ɫ` of the narrow transcription
//! are not written, as in espeak.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "მთელი";
pub const LETTERS: Option<&[&str; 26]> = None;

fn letter(c: char) -> Option<&'static str> {
    // Mtavruli (capitals, U+1C90..) fold onto Mkhedruli
    let c = if ('\u{1C90}'..='\u{1CBA}').contains(&c) { char::from_u32(c as u32 - 0x1C90 + 0x10D0)? } else { c };
    Some(match c {
        'ა' => "a",
        'ბ' => "b",
        'გ' => "ɡ",
        'დ' => "d",
        'ე' => "e",
        'ვ' => "v",
        'ზ' => "z",
        'თ' => "tʰ",
        'ი' => "i",
        'კ' => "k",
        'ლ' => "l",
        'მ' => "m",
        'ნ' => "n",
        'ო' => "o",
        'პ' => "p",
        'ჟ' => "ʒ",
        'რ' => "r",
        'ს' => "s",
        'ტ' => "t",
        'უ' => "u",
        'ფ' => "pʰ",
        'ქ' => "kʰ",
        'ღ' => "ɣ",
        'ყ' => "q",
        'შ' => "ʃ",
        'ჩ' => "tʃ",
        'ც' => "tsʰ",
        'ძ' => "dz",
        'წ' => "ts",
        'ჭ' => "c",
        'ხ' => "x",
        'ჯ' => "dʒ",
        'ჰ' => "h",
        // archaic letters still met in texts
        'ჱ' => "e",
        'ჲ' => "j",
        'ჳ' => "u",
        'ჴ' => "x",
        'ჵ' => "o",
        'ჶ' => "f",
        _ => return None,
    })
}

fn is_vowel(p: &str) -> bool {
    matches!(p, "a" | "e" | "i" | "o" | "u")
}

pub fn word(lw: &str) -> String {
    let src: Vec<char> = lw.chars().filter(|&c| letter(c).is_some()).collect();
    let mut ph: Vec<&str> = src.iter().filter_map(|&c| letter(c)).collect();
    // the changes Wiktionary's transcription shows and espeak does not make:
    for i in 0..ph.len() {
        let next = src.get(i + 1).copied();
        match ph[i] {
            // word-final voiced stops are voiceless and aspirated (ადვილად -> advilatʰ)
            "b" if next.is_none() => ph[i] = "pʰ",
            "d" if next.is_none() => ph[i] = "tʰ",
            "ɡ" if next.is_none() => ph[i] = "kʰ",
            // ვ before a voiceless obstruent is f (ავთანდილ aftʰandil)
            "v" if next.is_some_and(|c| "სშთტქკხცწფპჩჭ".contains(c)) => ph[i] = "f",
            // ნ before a velar is ŋ (ავანგარდი avaŋɡardi)
            "n" if next.is_some_and(|c| "გქკ".contains(c)) => ph[i] = "ŋ",
            _ => {}
        }
    }
    let n_syl = ph.iter().filter(|p| is_vowel(p)).count();
    let mut out = String::new();
    let mut syl = 0;
    for p in ph {
        if is_vowel(p) {
            syl += 1;
            if syl == 1 {
                out.push('ˈ');
            } else if syl % 2 == 1 && syl < n_syl {
                out.push('ˌ');
            }
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "ნული", "ერთი", "ორი", "სამი", "ოთხი", "ხუთი", "ექვსი", "შვიდი", "რვა", "ცხრა", "ათი", "თერთმეტი", "თორმეტი", "ცამეტი", "თოთხმეტი", "თხუთმეტი",
    "თექვსმეტი", "ჩვიდმეტი", "თვრამეტი", "ცხრამეტი",
];
const TWENTIES: [(&str, &str); 4] = [("ოცი", "ოცდა"), ("ორმოცი", "ორმოცდა"), ("სამოცი", "სამოცდა"), ("ოთხმოცი", "ოთხმოცდა")];
const HUNDREDS: [&str; 10] = ["", "ას", "ორას", "სამას", "ოთხას", "ხუთას", "ექვსას", "შვიდას", "რვაას", "ცხრაას"];

/// 1..99 as one word (the vigesimal system: 21-39 `ოცდა` + 1..19, 40 `ორმოცი`, 60, 80 ...).
fn below_100(n: u128) -> String {
    if n < 20 {
        return ONES[n as usize].into();
    }
    let (t, r) = ((n / 20 - 1) as usize, (n % 20) as usize);
    if r == 0 {
        TWENTIES[t].0.into()
    } else {
        format!("{}{}", TWENTIES[t].1, ONES[r])
    }
}

fn below_1000(n: u128, out: &mut Vec<String>, full: bool) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(if r == 0 { format!("{}ი", HUNDREDS[h]) } else { HUNDREDS[h].into() });
    }
    if r > 0 || (n == 0 && full) {
        out.push(below_100(r));
    }
}

/// A numeral with a case ending or postposition written after its digits: the nominative ი drops before the ending (`40-მა`
/// ორმოცმა, `20-ით` ოცით), and stays before -დან and the particles; the ა of რვა and ცხრა drops before a vowel (`8-ის` რვის).
/// A particle stands after the case or the postposition (`2-მაც` ორმაც, `2-ღა` ორიღა), and an ordinal has its ე before them
/// (`25-ეში` ოცდამეხუთეში): T. Burchuladze, norms of Georgian, ice.tsu.ge, 2019.
pub fn with_ending(n: u128, x: &str) -> Option<String> {
    const ENDINGS: &[&str] = &["მა", "მ", "ს", "ის", "ით", "ად", "ში", "ზე", "თან", "სთან", "ისთვის", "ისათვის", "ისკენ", "ისაკენ", "ისგან", "ისაგან", "სავით", "იდან", "დან", "მდე", "ამდე", "ვე", "იანი", "იანები", "იანების", "იანებში", "იან", "ი"];
    if x == "ე" {
        return ordinal(n); // 21-ე, 42-ე
    }
    let particle = ["ც", "აც", "ღა", "ვე"].into_iter().find(|p| x.strip_suffix(p).is_some_and(|c| ENDINGS.contains(&c) || c.is_empty() && *p != "აც" || c.starts_with('ე')));
    let case = particle.and_then(|p| x.strip_suffix(p)).unwrap_or(x);
    if let Some(c) = case.strip_prefix('ე') {
        return ["", "მ", "ს", "ში", "ზე", "სთან"].contains(&c).then(|| ordinal(n)).flatten().map(|o| format!("{o}{}", &x['ე'.len_utf8()..]));
    }
    // -ვე and -ოდე are part of the stem and stand before the case: 3-ვემ სამივემ
    let on_stem = ["ვე", "ოდე"].iter().any(|p| x.strip_prefix(p).is_some_and(|c| ["", "მ", "ს", "სი", "თი", "დ"].contains(&c)));
    if case.is_empty() || on_stem {
        return Some(format!("{}{x}", cardinal(n).join(" ")));
    }
    if let Some(p) = particle {
        // რვამაც: the ergative of a stem in a vowel is -მ
        let w = with_ending(n, case)?;
        return Some(if case == "მა" && w.ends_with('მ') { w + "აც" } else { w + p });
    }
    if !ENDINGS.contains(&x) {
        return None;
    }
    let mut v = cardinal(n);
    let last = v.pop()?;
    let stem = last.strip_suffix('ი');
    v.push(match (stem, x) {
        (Some(_), "დან") => format!("{last}დან"),
        (None, "დან") => format!("{}იდან", last.strip_suffix('ა')?),
        (Some(s), "მდე") => format!("{s}ამდე"),
        (Some(s), "მ") => format!("{s}მა"),
        (Some(s), x) => format!("{s}{x}"),
        (None, "მა") => format!("{last}მ"),
        (None, "ი") => last,
        (None, "ამდე") => format!("{last}მდე"),
        (None, x) if x.starts_with(['ი', 'ა']) => format!("{}{x}", last.strip_suffix('ა')?),
        (None, x) => format!("{last}{x}"),
    });
    Some(v.join(" "))
}

/// An ordinal with a case ending, a postposition or a particle: მეხუთეში, მერვესთან, მეასისათვის.
pub fn ordinal_with_ending(n: u128, x: &str) -> Option<String> {
    let case = ["ც", "ღა", "ვე"].iter().find_map(|p| x.strip_suffix(p)).unwrap_or(x);
    let case = case.strip_suffix("ისა").map_or(case.to_string(), |c| format!("{c}ის"));
    if x.is_empty() || !["", "მ", "ს", "ის", "ით", "ად", "ში", "ზე", "თან", "სთან", "ისთვის", "ისათვის", "ისკენ", "ისაკენ", "ისგან", "ისაგან", "იდან", "მდე"].contains(&case.as_str()) {
        return None;
    }
    let o = ordinal(n)?;
    Some(match o.strip_suffix('ი') {
        Some(stem) if x == "მ" => format!("{stem}მა"),
        Some(stem) if !case.is_empty() => format!("{stem}{x}"),
        None if x.starts_with(['ი', 'ა']) => format!("{}{x}", o.strip_suffix('ე')?),
        _ => o + x,
    })
}

/// The ordinal: მე-...-ე around the last part of the numeral (მეხუთე, მეოცე, ოცდამეერთე, ას მეერთე); the first is პირველი.
pub fn ordinal(n: u128) -> Option<String> {
    if n == 1 {
        return Some("პირველი".into());
    }
    let mut v = cardinal(n);
    let last = v.pop()?;
    let (head, tail) = TWENTIES.iter().find_map(|(_, t)| last.strip_prefix(t).filter(|r| !r.is_empty()).map(|r| (*t, r))).unwrap_or(("", &last));
    v.push(format!("{head}მე{}ე", tail.strip_suffix(['ი', 'ა'])?));
    Some(v.join(" "))
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["ნული".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let (b, m, k, r) = (n / 1_000_000_000, (n / 1_000_000) % 1000, (n / 1000) % 1000, n % 1000);
    for (v, name) in [(b, "მილიარდი"), (m, "მილიონი")] {
        if v > 0 {
            below_1000(v, &mut out, false);
            out.push(name.into());
        }
    }
    if k > 0 {
        if k > 1 {
            below_1000(k, &mut out, false);
        }
        out.push(if r == 0 { "ათასი".into() } else { "ათას".into() });
    }
    if r > 0 {
        below_1000(r, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "პროცენტი",
        '$' => "დოლარი",
        '€' => "ევრო",
        '£' => "გირვანქა სტერლინგი",
        '&' => "და",
        '+' => "პლუს",
        '@' => "ეტ",
        '°' => "გრადუსი",
        '=' => "ტოლია",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn numerals_with_endings() {
        for (n, x, w) in [
            (25, "ისათვის", "ოცდახუთისათვის"), (38, "ისკენ", "ოცდათვრამეტისკენ"), (9, "სავით", "ცხრასავით"), (5, "ამდე", "ხუთამდე"), (8, "მდე", "რვამდე"), (8, "იდან", "რვიდან"),
            (2, "ვე", "ორივე"), (3, "ვემ", "სამივემ"), (2, "ოდე", "ორიოდე"), (2, "ც", "ორიც"), (2, "მაც", "ორმაც"), (8, "მაც", "რვამაც"), (2, "საც", "ორსაც"), (2, "ისთვისაც", "ორისთვისაც"), (2, "სღა", "ორსღა"),
            (25, "ეში", "ოცდამეხუთეში"), (43, "ესთან", "ორმოცდამესამესთან"), (22, "ეღა", "ოცდამეორეღა"), (22, "ში", "ოცდაორში"),
        ] {
            assert_eq!(super::with_ending(n, x).as_deref(), Some(w), "{n}-{x}");
        }
    }

    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("საქართველო", "sˈakʰartʰvˌelo"),
            ("გამარჯობა", "ɡˈamardʒˌoba"),
            ("მადლობა", "mˈadloba"),
            ("თბილისი", "tʰbˈilisi"),
            ("წიგნი", "tsˈiɡni"),
            ("ტყე", "tqˈe"),
            ("ქალაქი", "kʰˈalakʰi"),
            ("ცხრა", "tsʰxrˈa"),
            ("ჩვენ", "tʃvˈen"),
            ("ღმერთი", "ɣmˈertʰi"),
            ("ჯაჭვი", "dʒˈacvi"),
            ("დედამიწა", "dˈedamˌitsa"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [
            (1, "ერთი"),
            (11, "თერთმეტი"),
            (20, "ოცი"),
            (21, "ოცდაერთი"),
            (31, "ოცდათერთმეტი"),
            (40, "ორმოცი"),
            (99, "ოთხმოცდაცხრამეტი"),
            (100, "ასი"),
            (200, "ორასი"),
            (1000, "ათასი"),
            (2024, "ორი ათას ოცდაოთხი"),
        ] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
