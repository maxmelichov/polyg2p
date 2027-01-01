//! Letter-name spelling for acronyms (es, it, de; English has its own in en.rs).

use crate::Lang;
use crate::{fr, pt, pl, uk, tr, nl, cs, el, ro, hu, fi, sv, id, ca, ar, am, bg, da, et, hr, lt, lv, sk, sl, ti, sw, ha, zu, xh, af, rw, sn, om, hi, mr, ne, bn, pa, gu, ta, te, kn, ml, si, ko, vi, ka, hy, kk, uz, az, sq, tl, ms, eo, la, mn, be, lb, th, lo, mk, nb};

fn names(lang: Lang) -> Option<&'static [&'static str; 26]> {
    const ES: [&str; 26] = [
        "a", "be", "θe", "de", "e", "efe", "xe", "aʧe", "i", "xota", "ka", "ele", "eme", "ene", "o", "pe", "ku",
        "ere", "ese", "te", "u", "uβe", "uβeðoβle", "ekis", "je", "θeta",
    ];
    const IT: [&str; 26] = [
        "a", "bi", "ʧi", "di", "e", "ɛffe", "ʤi", "akka", "i", "illuŋɡa", "kappa", "ɛlle", "ɛmme", "ɛnne", "ɔ", "pi",
        "ku", "ɛrre", "ɛsse", "ti", "u", "vu", "doppjavu", "iks", "ipsilon", "ʣɛta",
    ];
    const DE: [&str; 26] = [
        "aː", "beː", "tseː", "deː", "eː", "ɛf", "ɡeː", "haː", "iː", "jɔt", "kaː", "ɛl", "ɛm", "ɛn", "oː", "peː",
        "kuː", "ɛɾ", "ɛs", "teː", "uː", "faʊ", "veː", "ɪks", "ʏpsilɔn", "tsɛt",
    ];
    match lang {
        Lang::Es | Lang::EsLa | Lang::EsIn(_) => Some(&ES),
        Lang::It => Some(&IT),
        Lang::De => Some(&DE),
        Lang::En | Lang::Ru => None,
        Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => None,
        Lang::Fr | Lang::FrCa | Lang::FrBe => fr::LETTERS,
        Lang::Pt | Lang::PtPt => pt::letters(),
        Lang::Pl => pl::LETTERS,
        Lang::Uk => uk::LETTERS,
        Lang::Tr => tr::LETTERS,
        Lang::Nl => nl::LETTERS,
        Lang::Cs => cs::LETTERS,
        Lang::El => el::LETTERS,
        Lang::Ro => ro::LETTERS,
        Lang::Hu => hu::LETTERS,
        Lang::Fi => fi::LETTERS,
        Lang::Sv => sv::LETTERS,
        Lang::Id => id::LETTERS,
        Lang::Ca => ca::LETTERS,
        Lang::Ar | Lang::ArLev | Lang::ArLb | Lang::ArSy | Lang::ArJo | Lang::ArPs | Lang::ArPsRural | Lang::ArEg | Lang::ArSaid | Lang::ArGulf | Lang::ArNajd | Lang::ArHijz | Lang::ArBh | Lang::ArOm | Lang::ArBdw | Lang::ArIq | Lang::ArYe | Lang::ArSd | Lang::ArMa | Lang::ArDz | Lang::ArTn | Lang::ArLy => ar::LETTERS,
        Lang::Am => am::LETTERS,
        Lang::Bg => bg::LETTERS,
        Lang::Da => da::LETTERS,
        Lang::Nb => nb::LETTERS,
        Lang::Et => et::LETTERS,
        Lang::Hr | Lang::Sr | Lang::Bs => hr::LETTERS,
        Lang::Lt => lt::LETTERS,
        Lang::Mk => mk::LETTERS,
        Lang::Lv => lv::LETTERS,
        Lang::Sk => sk::LETTERS,
        Lang::Sl => sl::LETTERS,
        Lang::Ti => ti::LETTERS,
        Lang::Sw => sw::LETTERS,
        Lang::Ha => ha::LETTERS,
        Lang::Zu => zu::LETTERS,
        Lang::Xh => xh::LETTERS,
        Lang::Af => af::LETTERS,
        Lang::Rw => rw::LETTERS,
        Lang::Sn => sn::LETTERS,
        Lang::Om => om::LETTERS,
        Lang::Hi => hi::LETTERS,
        Lang::Mr => mr::LETTERS,
        Lang::Ne => ne::LETTERS,
        Lang::Bn => bn::LETTERS,
        Lang::Pa => pa::LETTERS,
        Lang::Gu => gu::LETTERS,
        Lang::Ta => ta::LETTERS,
        Lang::Te => te::LETTERS,
        Lang::Kn => kn::LETTERS,
        Lang::Ml => ml::LETTERS,
        Lang::Si => si::LETTERS,
        Lang::Lb => lb::LETTERS,
        Lang::Be => be::LETTERS,
        Lang::Mn => mn::LETTERS,
        Lang::La => la::LETTERS,
        Lang::Eo => eo::LETTERS,
        Lang::Ms => ms::LETTERS,
        Lang::Tl => tl::LETTERS,
        Lang::Sq => sq::LETTERS,
        Lang::Az => az::LETTERS,
        Lang::Uz => uz::LETTERS,
        Lang::Kk => kk::LETTERS,
        Lang::Hy | Lang::Hyw => hy::LETTERS,
        Lang::Ka => ka::LETTERS,
        Lang::Vi | Lang::ViSouth | Lang::ViCentral => vi::LETTERS,
        Lang::Th => th::LETTERS,
        Lang::Lo => lo::LETTERS,
        Lang::My => crate::my::LETTERS,
        Lang::Km => crate::km::LETTERS,
        Lang::Ko => ko::LETTERS,
        Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => None,
        Lang::Rules(i) => crate::ruleset::entry(i).rules().letters,
    }
}

const V: &str = "aeiouɛɔɪʊʏyøʌ";

/// Is `w` an acronym to spell out? (all caps, 2–5 letters, not pronounceable as a word)
pub fn is_acronym(w: &str) -> bool {
    if !w.chars().find(|&c| crate::chars::letter(c)).is_some_and(|c| c.is_ascii_uppercase()) {
        return false;
    }
    // KELC'H, NDYIA̱: an apostrophe or a mark inside belongs to a word
    if w.contains(['\'', '’']) || !w.is_ascii() && w.chars().any(crate::text::is_script_mark) {
        return false;
    }
    let letters: Vec<char> = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    let n = letters.len();
    if !(2..=5).contains(&n) || !letters.iter().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let vowel = |c: &char| "AEIOUY".contains(*c);
    let has_vowel = letters.iter().any(vowel);
    // spell unless it reads as a word (ONU, RAI, NATO): two letters, no vowel,
    // or an initial consonant cluster (FBI, SPD) mean letter names
    if n == 2 || !has_vowel || (!vowel(&letters[0]) && !vowel(&letters[1])) {
        return true;
    }
    // a run of three consonants (ADHD, OTSC) or a final cluster no word ends in
    // (ABN, AVG, APBJ) cannot be read as a word either
    let mut run = 0;
    for c in &letters {
        run = if vowel(c) { 0 } else { run + 1 };
        if run >= 3 {
            return true;
        }
    }
    if n >= 3 && !vowel(&letters[n - 1]) && !vowel(&letters[n - 2]) {
        let coda: String = letters[n - 2..].iter().collect::<String>().to_ascii_lowercase();
        // "ds" ends AIDS but not ODS / NDS
        if coda == "ds" && letters[n - 3] != 'I' {
            return true;
        }
        return !CODAS.contains(&coda.as_str());
    }
    false
}

/// The text with the short words of its headings in small letters. A line or sentence of several words, all in capitals, is a heading, so
/// NA in NA MA KANI is a word; TV, which has no vowel, is still spelled, and so are Roman numerals and what `known` refuses.
pub fn heading(text: &str, lang: Lang, known: &dyn Fn(&str) -> bool) -> Option<String> {
    // (I is ı in Turkish, Azerbaijani and the rule files that say so)
    let lower = |w: &str| match lang.rule_file() {
        Some(e) => e.rules().lower(w),
        None if matches!(lang, Lang::Tr | Lang::Az) => w.replace('I', "ı").replace('İ', "i").to_lowercase(),
        None => w.to_lowercase(),
    };
    // everything before `done` is in `out`
    let (mut out, mut done) = (String::new(), 0);
    let mut from = 0;
    let part = |c: char| crate::chars::letter(c) || crate::text::is_script_mark(c) || matches!(c, '\'' | '’' | '-');
    let ends = text.bytes().enumerate().filter(|&(i, c)| c == b'\n' || matches!(c, b'.' | b'!' | b'?') && text[i + 1..].starts_with(char::is_whitespace)).map(|(i, _)| i + 1);
    for end in ends.chain([text.len()]) {
        let line = &text[from..end];
        let words = || line.split(|c: char| !part(c)).filter(|w| w.contains(crate::chars::letter));
        // (capitals between letters of a script without capitals are acronyms: 西德克薩斯中質油（WTI）, 欧州連合（EU）)
        let small = |c: char| c.is_lowercase() || c.is_alphabetic() && !c.is_uppercase() && !matches!(c, '\0'..'\u{58F}' | '\u{A700}'..='\u{A7FF}');
        let capitals = crate::chars::any_byte(line, |b| b.is_ascii_uppercase()) && !crate::chars::any_byte(line, |b| b.is_ascii_lowercase());
        if capitals && !line.contains(small) && words().nth(1).is_some() {
            for w in words() {
                let at = w.as_ptr() as usize - line.as_ptr() as usize;
                // (mt XI TRID?: xi is a word)
                let word = lang.rule_file().is_some() && crate::numtail::is_word(lang, &line[..at], w, &line[at + w.len()..]);
                let roman = !word && w.bytes().all(|b| matches!(b, b'I' | b'V' | b'X'));
                if (is_acronym(w) || lang.base() == Lang::De && crate::de::spelled_acronym(w)) && w.contains(['A', 'E', 'I', 'O', 'U', 'Y']) && !roman && !said_by_letter(w, lang) && fixed(w, lang).is_none() && known(&lower(w)) {
                    out.push_str(&text[done..from + at]);
                    out.push_str(&lower(w));
                    done = from + at + w.len();
                }
            }
        }
        from = end;
    }
    if done == 0 {
        return None;
    }
    out.push_str(&text[done..]);
    (out != text).then_some(out)
}

/// Dutch ones, also written in small letters (apk, cao).
pub(crate) const NL_BY_LETTER: &[&str] = &["ADHD", "AOW", "APK", "CAO", "EEG", "EHBO", "ICT", "ROC", "VWO", "WAO", "WIA"];

/// es: las ONG, /las oenejés/; ro: [omese], [oenge], [imeme].
/// URL, HIV, CIA, SUV: they would make a word (German suf, Dutch hif) that nobody says.
fn said_by_letter(w: &str, lang: Lang) -> bool {
    use Lang::*;
    let common = match w {
        "URL" => true,
        "HIV" => matches!(lang, De | Nl | Fr | Pt | PtPt | It | Ca | Cs | Sk | Da | Nb | Sv | Tr | Id | Af | Vi),
        "CIA" => matches!(lang, Nl | Fr | Pl | Cs | Sk | Da | Nb | Sv | Fi | Et | Tr | Lt | Id | Af | Vi),
        "SUV" => matches!(lang, De | Nl | Fr | PtPt | Da | Nb | Id | Af | Vi),
        "CEO" => matches!(lang, Sv | Nb | Af | Ms),
        _ => false,
    };
    let list: &[&str] = match lang {
        Lang::De => &["USA", "AOK", "IOK"],
        Lang::Fr => &["OMS", "ONG", "OCDE", "IRM", "ENS", "ISS", "ARN", "UMP", "AOC", "IUT", "AMP", "USA", "URSS"],
        Lang::Es | Lang::EsLa | Lang::EsIn(_) => &["ONG"],
        Lang::Pt | Lang::PtPt if crate::pt::is_european() => &["OMS", "ONG"],
        Lang::Pt => &["OMS"],
        Lang::It => &["OMS", "ONG"],
        Lang::Ca => &["ONG", "EUA"],
        Lang::Ro => &["OMS", "ONG", "IMM"],
        Lang::Nl => NL_BY_LETTER,
        Lang::Cs | Lang::Da | Lang::Lb => &["USA"],
        // parties and unions of southern and eastern Africa that have a vowel; other capitals with a vowel are names and words (DAR ES SALAAM)
        l if matches!(l.code(), "af" | "sw" | "zu" | "xh" | "sn" | "nso" | "ny" | "ln" | "lg" | "kam" | "umb") => &["ANC", "EFF", "IFP", "EAC", "IEC", "ICC"],
        Lang::Hr | Lang::Bs | Lang::Sr => &["SAD", "BiH", "FBiH"],
        Lang::Lt => &["JAV"],
        _ => &[],
    };
    common || list.contains(&w)
}

/// Acronyms with a reading of their own, neither the word the letters make nor all their names. ro: [oenge], [pisi], [sivi].
pub(crate) fn fixed(w: &str, lang: Lang) -> Option<&'static str> {
    Some(match (lang, w) {
        (Lang::It, "INPS") => "ˈinps",
        (Lang::It, "CISL") => "ʧˈizl",
        (Lang::It, "ASL") => "ˈazl",
        (Lang::It, "CGIL") => "ʧˌiʤˌiˈɛlle",
        (Lang::It, "INAIL") => "ˈinail",
        (Lang::It, "FIAT") => "fˈiat",
        (Lang::It, "ISEE") => "izˈɛe",
        (Lang::Ca, "OMS") => "ˈɔms",
        // the English names of the letters
        (Lang::De | Lang::Cs | Lang::Sk | Lang::Hu | Lang::Lt | Lang::Lv, "CEO") => "sˌiːiːˈoː",
        (Lang::Fi | Lang::Et, "CEO") => "sˌiːiːˈou",
        (Lang::Nl, "CEO") => "sˌiiˈoː",
        (Lang::Pl | Lang::Sl | Lang::Tr, "CEO") => "sˌiiˈɔ",
        (Lang::Fr | Lang::Es | Lang::EsLa | Lang::EsIn(_) | Lang::It | Lang::Pt | Lang::PtPt | Lang::Ca | Lang::Hr | Lang::Ro | Lang::Da | Lang::Id, "CEO") => "sˌiiˈo",
        (Lang::De, "CIA") => "sˌiːaɪˈɛɪ",
        (Lang::Tr, "VIP") => "vˈip",
        (Lang::Vi, "CEO") => "sˌi1ˌi1ˈə7w",
        (Lang::Az, "SSRİ") => "ˌesˌesˌerˈi",
        (Lang::Ro, "ONG") => "ˌoˌenʤˈe",
        (Lang::Ro, "PC") => "pˌisˈi",
        (Lang::Ro, "CV") => "sˌivˈi",
        _ => return None,
    })
}

/// Is `w` spelled out in `lang`, or read as `fixed` says?
pub fn is_spelled(w: &str, lang: Lang) -> bool {
    // (every one has a capital; most words have none)
    if w.bytes().all(|b| !b.is_ascii_uppercase()) && (w.is_ascii() || !w.contains(char::is_uppercase)) {
        return false;
    }
    // Amt, kommt, neemt: -mt ends words in German and Dutch
    let word = matches!(lang.base(), Lang::De | Lang::Nl) && w.len() > if lang.base() == Lang::Nl { 3 } else { 2 } && w.ends_with("MT") && w[..w.len() - 2].ends_with(['A', 'E', 'I', 'O', 'U']);
    is_acronym(w) && !word || said_by_letter(w, lang) || fixed(w, lang).is_some() || lang == Lang::Az && az::is_spelled(w) || accented_names(lang) && is_accented_acronym(w)
}

/// A short symbol written in mixed case with no vowel letter (pH, dB): it cannot be read as a word of any
/// language, so it is spelled.
pub fn is_mixed_case_symbol(w: &str) -> bool {
    let n = w.chars().count();
    (2..=4).contains(&n)
        && w.chars().all(|c| c.is_ascii_alphabetic())
        && w.chars().skip(1).any(|c| c.is_ascii_uppercase())
        && w.chars().any(|c| c.is_ascii_lowercase())
        && !w.chars().any(|c| "aeiouyAEIOUY".contains(c))
}

/// Two-consonant word endings that read as a syllable coda (FARC, USP, AIDS).
const CODAS: &[&str] = &[
    "st", "nt", "nd", "lt", "rt", "ns", "rs", "ls", "ks", "ts", "ps", "rk", "lk", "nk", "sk", "rd", "ld", "rn", "ln", "rm",
    "lm", "mp", "rl", "ng", "ch", "sh", "th", "ck", "ll", "ss", "tt", "nn", "rr", "ff", "pp", "mm", "ph", "rc", "sp", "nc",
    "ds", "lf", "rf", "rb", "rp", "ct", "pt", "ft", "mb", "lp", "lb", "nf", "ms", "cs", "gs", "bs",
];

fn accented_names(lang: Lang) -> bool {
    matches!(lang, Lang::Sk | Lang::Sl | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Pl | Lang::Lt | Lang::Lv | Lang::Eo)
}

fn accented_name(c: char, table: &[&str; 26], lang: Lang) -> Option<String> {
    use unicode_normalization::UnicodeNormalization;
    let l = c.to_lowercase().next().unwrap_or(c);
    let base = match l { 'đ' => 'd', 'ł' => 'l', l => l.nfd().next()? };
    if !base.is_ascii_lowercase() {
        return None;
    }
    let name = table[(base as u8 - b'a') as usize];
    Some(match (l, lang) {
        ('ķ', _) => "ceː".into(),
        ('ŭ', _) => "wo".into(),
        ('ć', _) => "tɕɛ".into(),
        ('đ', _) => "dʑɛ".into(),
        ('ł', _) => "ɛw".into(),
        ('č' | 'ĉ', _) => name.replace("ts", "ʧ"),
        ('š' | 'ŝ', _) => name.replace('s', "ʃ"),
        ('ž' | 'ż', _) => name.replacen('z', "ʒ", 1),
        ('ĵ', _) => name.replace('j', "ʒ"),
        ('ĝ', _) => name.replace('ɡ', "ʤ"),
        ('ĥ', _) => name.replace('h', "x"),
        ('ś', _) => name.replace('s', "ɕ"),
        ('ź', _) => name.replacen('z', "ʑ", 1),
        ('ť' | 'ď' | 'ģ', _) => name.replace('t', "c").replace(['d', 'ɡ'], "ɟ"),
        ('ľ' | 'ļ', _) => name.replace('l', "ʎ"),
        ('ň' | 'ņ' | 'ń', _) => name.replace('n', "ɲ"),
        _ => name.into(),
    })
}

/// An acronym with a letter that has a mark: 2-5 capitals without a vowel (SŽ, ŽSR), or with one only at the end (ŠPÚ). TRŽ, ŠTVRŤ (r and l
/// carry a syllable) and ŠLA are words in capitals.
fn is_accented_acronym(w: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    let l: Vec<char> = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    if w.is_ascii() || !(2..=5).contains(&l.len()) || !l.iter().all(|&c| c.is_uppercase() && (c as u32) < 0x250) {
        return false;
    }
    let base: Vec<char> = l.iter().filter_map(|&c| c.nfd().next()).collect();
    let vowel = |c: &char| "AEIOUYƏIØÆ".contains(*c);
    let n = base.len();
    let liquid = |c: &char| matches!(c, 'R' | 'L' | 'Ł');
    n == l.len() && !base[..n - 1].iter().any(vowel) && !base[1..n - 1].iter().any(liquid) && !(vowel(&base[n - 1]) && (n < 3 || matches!(base[1], 'V' | 'W')))
}

/// Two letters that are one letter of the alphabet (sk ch, hr lj, sq xh): alone they stand for their sound, not for two names.
fn digraph(w: &str, lang: Lang) -> bool {
    let l: &[&str] = match lang {
        Lang::Cs | Lang::Sk => &["ch", "dz", "dž"],
        Lang::Hr | Lang::Bs | Lang::Sr => &["lj", "nj", "dž"],
        Lang::Hu => &["cs", "dz", "dzs", "gy", "ly", "ny", "sz", "ty", "zs"],
        Lang::Es | Lang::EsLa | Lang::Ca => &["ch", "ll", "ny"],
        Lang::Pl => &["ch", "cz", "dz", "dź", "dż", "rz", "sz"],
        Lang::Sq => &["dh", "gj", "ll", "nj", "rr", "sh", "th", "xh", "zh"],
        _ => &[],
    };
    l.contains(&w)
}

/// Sounds without a word: they are said as written, never as letters.
const MURMURS: &[&str] = &[
    "bzz", "bzzz", "шшт",
    "hm", "hmm", "hmmm", "hmmmm", "mm", "mmm", "mhm", "mhmm", "pst", "psst", "pssst", "sh", "shh", "shhh", "ssh", "sss", "šš", "ššš", "şş", "şşş", "brr", "brrr", "grr", "grrr", "rrr", "zzz", "pff",
    "pfft", "tss", "ts", "tst", "psh", "pšt", "hmph", "mmh", "хм", "хмм", "гм", "кш", "мм", "ммм", "тс", "тсс", "псст", "брр", "ррр", "зззз", "шш", "шшш",
];

/// Is `w` (small letters) a sound of the list, with its letters said longer or shorter: pfff, brrrr, psssst, хммм?
pub fn murmur(w: &str) -> bool {
    let once = |w: &str| {
        let mut s: Vec<char> = crate::chars::vec(&w);
        s.dedup();
        s
    };
    if MURMURS.contains(&w) {
        return true;
    }
    let (n, s) = (w.chars().count(), once(w));
    // (pp and xx are letters; one letter alone is held three times)
    n > s.len() && (s.len() > 1 || n > 2) && MURMURS.iter().any(|m| once(m) == s)
}

/// Does the reading of a word have no vowel and no syllabic consonant (`kg`, `t.` of an unknown abbreviation)? Then it is no word.
pub fn no_vowel(ph: &str) -> bool {
    // (nearly every word has one of the first six)
    !crate::chars::any_byte(ph, |b| matches!(b, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')) && ph.chars().any(crate::chars::letter) && !ph.chars().any(|c| "aɑɒæɐeəɘɛɜɞiɨɪoɔøœɶuʉʊʌɤɯʏyᵻɚɝãẽĩõũỹɵ\u{0329}\u{030D}".contains(c))
}

/// Short forms that people type in small letters and that are no word of these languages: fbi, usb. dna is a word in five of them (Polish and Czech: of the bottom).
const SMALL: [&[u8; 3]; 13] = [b"abc", b"cpu", b"dna", b"fbi", b"gpu", b"hbo", b"ibm", b"kgb", b"mba", b"nba", b"ufc", b"url", b"usb"];

/// Short forms of one language: organisations and papers.
fn own_small(c: &str) -> &'static [&'static str] {
    match c {
        "es" => &["bbva", "cne", "cnte", "dni", "fmi", "ong", "pbi", "tve", "ugt"],
        _ => &[],
    }
}

/// etc and the Spanish dpto without their full stop, written out.
fn no_stop(w: &str, c: &str) -> Option<&'static str> {
    if !matches!(w, "etc" | "dpto") {
        return None;
    }
    Some(match (w, c) {
        ("etc", "es") => "etcétera",
        ("etc", "ca") => "etcètera",
        ("etc", "it") => "eccetera",
        ("etc", "pt") => "etcétera",
        ("etc", "de" | "nl") => "et cetera",
        ("dpto", "es") => "departamento",
        _ => return None,
    })
}

/// The text with those in capitals, which are read letter by letter; a web or mail address keeps its letters. So does the number of a
/// century in small letters after its noun: siglo xviii.
pub fn small_capitals(text: &str, lang: Lang) -> Option<String> {
    let c = lang.code().split('-').next().unwrap_or("");
    if !matches!(c, "es" | "ca" | "it" | "pt" | "fr" | "de" | "nl" | "sv" | "da" | "ro" | "pl" | "cs" | "sk" | "sl" | "hr" | "hu" | "fi" | "et" | "lv" | "lt" | "tr" | "af" | "id" | "ms") {
        return None;
    }
    let century = |before: &str| {
        let w = before.trim_end_matches(' ').rsplit(|x: char| !x.is_alphabetic()).next().unwrap_or("");
        matches!((c, w.to_lowercase().as_str()), ("es", "siglo" | "siglos") | ("ca", "segle" | "segles") | ("pt", "século" | "séculos") | ("it", "secolo") | ("ro", "secolul" | "secolului"))
    };
    let b = text.as_bytes();
    let part = |x: Option<&u8>| x.is_some_and(|x| x.is_ascii_alphanumeric() || !x.is_ascii() || b"@/_".contains(x));
    let mut out = String::new();
    let (mut i, mut done) = (0, 0);
    while i < b.len() {
        let start = i;
        while i < b.len() && b[i].is_ascii_lowercase() {
            i += 1;
        }
        // (three or four letters but for the Roman numerals)
        let numeral = (1..=5).contains(&(i - start)) && b[start..i].iter().all(|x| matches!(x, b'i' | b'v' | b'x'));
        if numeral || (3..=4).contains(&(i - start)) {
            let w = &text[start..i];
            let roman = numeral && start > 0 && b[start - 1] == b' ' && century(&text[..start]);
            let listed = (i - start == 3 && SMALL.iter().any(|s| s[..] == b[start..i])) && !(w == "dna" && matches!(c, "pl" | "cs" | "sk" | "sl" | "hr")) || own_small(c).contains(&w);
            let full = no_stop(w, c).filter(|_| b.get(i) != Some(&b'.') || w == "dpto");
            if roman || listed || full.is_some() {
                let before = start > 0 && (part(b.get(start - 1)) || b[start - 1] == b'.');
                let after = part(b.get(i)) || b.get(i) == Some(&b'.') && part(b.get(i + 1));
                if !before && !after {
                    out.push_str(&text[done..start]);
                    match full {
                        Some(f) => out.push_str(f),
                        None => out.push_str(&w.to_ascii_uppercase()),
                    }
                    // the stop of dpto. ends no sentence when a word follows
                    done = if w == "dpto" && b.get(i) == Some(&b'.') && b.get(i + 1) == Some(&b' ') { i + 1 } else { i };
                }
            }
        }
        i = i.max(start + 1);
    }
    if done == 0 {
        return None;
    }
    out.push_str(&text[done..]);
    Some(out)
}

/// Consonant letters read by their names, when the language has names for them: Latin letters as sounds, others in the language's own
/// letters (`бэ дэ`), which are words to read (the flag). `None` for a murmur (hm, pst) and for words with an apostrophe.
pub fn letter_names(w: &str, lang: Lang) -> Option<(String, bool)> {
    let lw = w.to_lowercase();
    if w.chars().count() > 8 || !w.chars().all(crate::chars::letter) || murmur(&lw) {
        return None;
    }
    if digraph(&lw, lang) {
        return None;
    }
    if names(lang).is_some() && w.chars().all(|c| (c as u32) < 0x250) {
        return spell(w, lang).filter(|s| !s.is_empty()).map(|s| (s, false));
    }
    let up: Vec<char> = w.chars().flat_map(char::to_uppercase).collect();
    let all = |f: &dyn Fn(char) -> Option<String>| up.iter().map(|&c| f(c)).collect::<Option<Vec<_>>>().map(|v| (v.join(" "), true));
    match lang {
        Lang::Bg | Lang::Mk | Lang::Sr | Lang::Hr | Lang::Bs => all(&|c| balkan_letter(c, lang).map(String::from)),
        Lang::Be | Lang::Mn => all(&|c| be_letter(c).map(String::from)),
        Lang::Uk => all(&|c| cyrillic_letter(c, true).map(String::from)),
        Lang::Kk => all(&|c| kk_letter(c)),
        _ => None,
    }
}

/// The Kazakh names of the consonants have ы, those of к г are кі гі (resmihat.kz, "Қысқартылған сөздерді қолдану").
fn kk_letter(c: char) -> Option<String> {
    let l = c.to_lowercase();
    if "АӘЕЁИІОӨУҰҮЫЭЮЯ".contains(c) {
        return Some(l.collect());
    }
    c.is_alphabetic().then(|| format!("{l}{}", if "КГ".contains(c) { 'і' } else { 'ы' }))
}

/// A Cyrillic acronym of a consonant pair and a vowel (БДУ, ЗСУ, МГУ) is read by the names of its letters (БДУ бэ-дэ-у); these few are words.
fn consonant_pair(l: &[char], vowel: &dyn Fn(char) -> bool, lang: Lang) -> bool {
    let w: String = l.iter().collect();
    let word = matches!(w.as_str(), "СМИ" | "ЗМІ" | "ГРУ") || lang == Lang::Be && w == "ЗША";
    l.len() == 3 && !vowel(l[0]) && !vowel(l[1]) && vowel(l[2]) && !word
}

#[rustfmt::skip]
const SHAPES_DA: (&str, &str) = (
    " bh bj bl br ch chl chr cl cr cz dh dj dr dv dz fj fl fn fr gh gj gl gm gn gr gw hj hr hv kh kj kl kn kr kv lj ll mc mcc mck mj ng nj pf ph pj pl pn pr ps pt qv rh rw sc sch schj schl schm schn schr schw scl scr sf sh shr sj sk skj skl skr skv sl sm sn sp spj spl spr sq sr st stj str sv sw tch th thr tj tr ts tv tw tz vl vr wh wl wr xb zh zl zw ",
    " bb bbs bs bsk bst bt cc ch chs cht ck cks cs ct cts dd dr ds dsk dst dt dth ff ffs fs ft fth fts gd gg gh ghs ght gl gn gns gs gsk gst gt gts hd hh hhh hl hls hm hn hns hr hrt hs jd jf jl jls jn jr js jst jt kh ks kst kt kts lch lck ld lds ldsk ldt lf lff lfs lg lgs lgt lk lks ll lls lm lms lmsk ln lp lph ls lsh lsk lst lt lth lts ltz lv lz mb mf mm mn mp mps ms msk mst mt nc nch nck nd nds ndsk ndst ndt ng ngs ngst ngt nh nk nks nkt nn nns ns nsk nst nsts nt nth nts ntz nx nz pp pps ps pt rb rc rch rck rd rds rdt rf rff rft rfts rg rgh rgs rgsk rgt rj rk rks rkt rl rld rls rm rms rmt rn rns rnt rp rph rps rpt rr rs rsch rsh rsk rst rt rth rts rtz rv rvs rz sch sh sk sp ss st sts sz tch th ths ts tsch tt tz vl vn vns vnt vs vst vt wd wds wk wks wl wls wn wns ws xt xts zz ",
);
#[rustfmt::skip]
const SHAPES_SV: (&str, &str) = (
    " bh bj bl br ch chl chr cl cr cz dh dj dr dv fh fj fl fn fr gh gj gl gm gn gr gw hj hv kh khm kj kl kn kp kr kv lj ll mc mcc mck mj nj pf ph pj pl pn pr ps qv rh rw sc sch schl schm schn schr schv schw scr sf sh shr sj sk skj skl skr skv sl sm sn sp spj spl spr sq sr st stj str sv sw sz tch th thr tj tr ts tv tw tz vl vr wh wl wr xb zd zl ",
    " bb bbs bbt bbts bs cc ch chs cht chts ck cks ckt ckts cs ct cts dd dds dh dhs ds dsk dsks dskt dt dth dts dz ff ffs fft ffts fs ft fth fts gd gds gg ggd ggds ggs ggt ggts gh ghs ght ghts gm gms gn gns gnt gnts gs gt gts hh hhh hl hls hm hn hns hr hrn hrs hs jd jdh jds jk jks jl jp jps js jt jts kh kk kks ks kt kts lb lch lck ld ldh lds ldt ldts lf lff lfs lft lfts lg lgs lj ljd ljds ljs ljt ljts lk lks ll lld llds lls llt llts lm lms ln lns lp lph lps lpt lpts ls lsh lsk lsks lskt lst lsts lt lth lts ltz lv lvd lvds lvs lvt lz mb mbs md mds mf mfs mm mms mn mnd mnds mns mnt mnts mp mps mpt mpts ms msk msks mskt mst msts mt mts nc nch nchs nck nd ndh nds ndsk ndt ndts ng ngd ngds ngh ngns ngs ngst ngt ngts nh nj njd njs nk nks nkt nkts nn nns nnt nnts ns nsch nsk nsks nskt nst nsts nt nth nts ntz nx nz ph pp pps ppt ppts ps psk psks pskt pt pts rb rbs rc rch rck rd rdh rds rdt rf rff rfs rft rfts rg rgh rgs rgsk rgt rgts rj rjd rjds rjs rjt rjts rk rks rkt rkts rl rld rlds rls rm rmd rmds rms rmt rmts rn rns rnt rnts rp rps rpt rpts rr rrn rrs rrt rrts rs rsch rsh rsk rsks rskt rss rst rsts rt rth rts rtz rv rvd rvds rvs rvt rvts rz sch schs sh shs sk sks skt skts sm sms sp sps ss sst ssts st sth sts sz tch tchs th ths tm tms tr ts tsch tsk tsks tskt tt tts tz vd vds vn vs vt vts wd wds wk wks wl wls wn wns ws xs xt xts zz ",
);

/// The letter names of a short word of small letters that no word is shaped like (adhd, dbu, smhi): an abbreviation, not for a model to read.
pub(crate) fn no_word(w: &str, lang: Lang) -> Option<String> {
    let (onsets, codas) = if lang == Lang::Da { SHAPES_DA } else { SHAPES_SV };
    if !(3..=5).contains(&w.len()) || !w.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let vowel = |c: char| "aeiouy".contains(c);
    let (first, last) = (w.find(vowel)?, w.rfind(vowel)?);
    let is = |list: &str, x: &str| x.len() < 2 || list.split(' ').any(|k| k == x);
    if is(onsets, &w[..first]) && is(codas, &w[last + 1..]) {
        return None;
    }
    spell(w, lang)
}

/// Spell `w` letter by letter: secondary stress on each letter, primary on the last.
pub fn spell(w: &str, lang: Lang) -> Option<String> {
    if let Some(ph) = fixed(w, lang) {
        return Some(ph.to_string());
    }
    let table = names(lang)?;
    // hu: sz is one letter, named esz (MSZP, NSZK)
    let hu_sz = lang == Lang::Hu && w.to_ascii_lowercase().contains("sz");
    let digraph = if hu_sz { w.to_ascii_lowercase().replace("sz", "ſ") } else { String::new() };
    let letters: Vec<&str> = (if hu_sz { digraph.as_str() } else { w })
        .chars()
        .filter(|c| c.is_alphabetic())
        .filter_map(|c| match c.to_lowercase().next().unwrap_or(c) {
            c if lang == Lang::Az && az::letter_name(c).is_some() => az::letter_name(c),
            'ñ' => Some("eɲe"),
            'ç' => Some(match lang { Lang::Fr => "sesedij", _ => "sedilja" }),
            'ſ' if hu_sz => Some("ɛss"),
            'ß' => Some("ɛstsɛt"),
            c if c.is_ascii_alphabetic() => Some(table[(c as u8 - b'a') as usize]),
            _ => None,
        })
        .collect();
    // ro: inside an acronym the consonants are fe, le, me, ne, re, se (DOOM 3: FMI [femei], SMS [semese], CFR [čefere]); alone ef, el, em ...
    let letters: Vec<&str> = if lang == Lang::Ro && letters.len() > 1 {
        letters.into_iter().map(|n| match n { "ef" => "fe", "el" => "le", "em" => "me", "en" => "ne", "er" => "re", "es" => "se", n => n }).collect()
    } else {
        letters
    };
    // ŽSR, SŽ, ŁKS: the names of the letters with a mark
    let marked: Vec<String>;
    let letters: Vec<&str> = if !w.is_ascii() && accented_names(lang) {
        marked = w.chars().filter(|c| crate::chars::letter(*c)).filter_map(|c| accented_name(c, table, lang)).collect();
        marked.iter().map(String::as_str).collect()
    } else {
        letters
    };
    let mut out = String::new();
    for (k, &name) in letters.iter().enumerate() {
        let mark = if k + 1 == letters.len() { "ˈ" } else { "ˌ" };
        if name.contains('ˈ') {
            // a name of two syllables and more marks its own stress (ast `ˈefe`)
            out.push_str(&name.replace('ˈ', mark));
            continue;
        }
        let pos = name.find(|c: char| V.contains(c)).unwrap_or(0);
        out.push_str(&name[..pos]);
        out.push_str(mark);
        out.push_str(&name[pos..]);
    }
    Some(out)
}

/// Cyrillic (and Armenian) capitals (ru, uk, kk, hy): the letter names, in Cyrillic so the language's own engine reads them, when `w` is an
/// acronym: 2-5 letters with no vowel at all, or one of the short explicit list (США, ЕС). Vowelled acronyms read as words stay words.
pub fn cyrillic_acronym(w: &str, lang: Lang, shouted: bool) -> Option<String> {
    let uk = lang == Lang::Uk;
    let letters: Vec<char> = crate::chars::vec(&w);
    let n = letters.len();
    if !(2..=5).contains(&n) {
        return None;
    }
    if matches!(lang, Lang::Bg | Lang::Mk | Lang::Sr | Lang::Hr | Lang::Bs) {
        let listed = match lang {
            // lexicalized with full letter names
            Lang::Mk if w == "СССР" => return Some("е́с е́с е́с е́р".into()),
            Lang::Mk if w == "МТ" => return Some("е́м те́".into()),
            Lang::Bg => matches!(w, "ЕС" | "ВМРО"),
            Lang::Mk => matches!(w, "ЕУ" | "ВМРО" | "ОН" | "ООН"),
            // НСА like NSA in Latin letters
            _ => matches!(w, "ЕУ" | "УН" | "САД" | "ОУН" | "НСА"),
        };
        let vowel = |c: char| "АЕИОУЪЮЯ".contains(c);
        if !listed && letters.iter().any(|&c| vowel(c)) && (shouted || !consonant_pair(&letters, &vowel, lang)) {
            return None;
        }
        return Some(letters.iter().map(|&c| balkan_letter(c, lang)).collect::<Option<Vec<_>>>()?.join(" "));
    }
    // be: the vowelless ones (СССР) and БДУ; ЗША is a word [ʂːa]. The same names in the languages of the rule files that read them (not Church Slavonic); ХХ is a
    // Roman numeral there
    if lang.rule_file().is_some_and(|e| !e.rules().reads("э") || letters.iter().all(|&c| c == 'Х')) {
        return None;
    }
    if lang == Lang::Be || lang.rule_file().is_some() {
        let vowel = |c: char| "АЕЁИІОУЫЭЮЯӘӨҮӐӖӲӦ".contains(c);
        if !shouted && consonant_pair(&letters, &vowel, lang) {
            return Some(letters.iter().map(|&c| if vowel(c) { Some(c.to_lowercase().to_string()) } else { be_letter(c).map(String::from) }).collect::<Option<Vec<_>>>()?.join(" "));
        }
        return letters.iter().map(|&c| be_letter(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    }
    if lang == Lang::Hy {
        return armenian_acronym(&letters, shouted);
    }
    // kk: the names have ы, к г are кі гі: ЖШС жы-шы-сы, ҚҚС қы-қы-сы; one with a vowel (БАҚ, СІМ) is a word
    // (resmihat.kz, "Қысқартылған сөздерді қолдану"). ХХ is a Roman numeral.
    if lang == Lang::Kk {
        let vowel = |c: &char| "АӘЕЁИІОӨУҰҮЫЭЮЯЬЪ".contains(*c);
        if letters.iter().all(|&c| c == 'Х') {
            return None;
        }
        // АҚШ, БҰҰ, ҒЗИ: two consonants at the end or at the start, or two vowels, make no syllable
        let syllable = !(vowel(&letters[0]) == vowel(&letters[1]) || !vowel(&letters[n - 1]) && !vowel(&letters[n - 2]) || vowel(&letters[n - 1]) && vowel(&letters[n - 2]));
        if letters.iter().any(vowel) && (syllable || shouted || n > 4) {
            return None;
        }
        return letters.iter().map(|&c| kk_letter(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    }
    // mn: the vowelless ones (ХХК, ДНБ) by the names of the letters; the others stay words
    if lang == Lang::Mn {
        if letters.iter().all(|&c| c == 'Х') {
            return None;
        }
        return letters.iter().map(|&c| be_letter(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    }
    if !uk {
        return russian_acronym(w, &letters, shouted, &|_| true);
    }
    let vowel = |c: &char| "АЕЄИІЇОУЮЯ".contains(*c);
    let names: Vec<&str> = letters.iter().map(|&c| cyrillic_letter(c, uk)).collect::<Option<_>>()?;
    let cluster = |s: &[char]| s.iter().all(|c| !vowel(c));
    // a vowelless token is an acronym, and one of two consonants and a vowel (ЗСУ, СБУ); every other token with a vowel is a word the engine reads
    (cluster(&letters) || !shouted && consonant_pair(&letters, &|c| vowel(&c), lang)).then(|| names.join(" "))
}

/// Acronyms read by the names of their letters even in a line of capitals or without the lexicon. МГУ, ЛГУ and ОРТ are in the lexicon
/// too, as forms of мочь and лгать and as a word.
const RUSSIAN_LETTERS: &[&str] = &[
    "МГУ", "ЛГУ", "НГУ", "КФУ", "НГТУ", "ВШЭ", "НЛО", "ЭВМ", "ЦРУ", "РККА", "АССР", "УССР", "АПК", "ПВО", "ВТО", "ВСУ", "УВД", "УМВД", "НКО", "НПО", "МФА", "МФО", "МСФО", "ГМО", "ОКБ", "ОПК", "ОПГ", "ЭКГ", "ИНН", "НБА", "АЗС", "АТС",
    "ТБО", "ФСО", "ИВЛ", "ОРЗ", "ОРТ", "ГТО", "ИКТ", "УДК", "УК", "АО", "ИП", "ИИ", "ОАО", "ООО", "ОАЭ", "ЕЭС", "ЕАЭС", "ОБСЕ", "ОГПУ", "ОВД", "ОМВД", "ГБУ",
];

/// Russian acronyms by the names of their letters (gramota.ru, Письмовник, "Как правильно употреблять аббревиатуры"): those without a
/// vowel (СССР, РПЦ), and as a rule those whose one vowel stands first or last (МДА, УТП, АБС); the others are read as words (МИД, МХАТ,
/// ООН), and so are СМИ and СКА. A word of the language in capitals is not an acronym: ЖДУ, ВСЮ, АКТ (`is_word`, the small letters), and
/// in a line of capitals only the listed ones and those without a vowel are.
fn russian_acronym(w: &str, l: &[char], shouted: bool, is_word: &dyn Fn(&str) -> bool) -> Option<String> {
    let vowel = |c: &char| "АЕЁИОУЫЭЮЯ".contains(*c);
    // the letter о is written ъо, which reads the same and is not the preposition: ООО Стархаус
    let name = |c: char| if c == 'О' { Some("ъо") } else { cyrillic_letter(c, false) };
    let names = |from: usize| l[from..].iter().map(|&c| name(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    match w {
        "США" => return Some("сэ шэ а".into()),
        // the same page: [фэ] for эф
        "ФРГ" | "ФБР" => return names(1).map(|r| format!("фэ {r}")),
        "ЦСКА" => return Some("цэ эс ка".into()),
        "ГИБДД" => return Some("ги бэ дэ дэ".into()),
        "ЕС" => return names(0),
        _ => {}
    }
    let vowels = l.iter().filter(|c| vowel(c)).count();
    // МБОУ, ФГБОУ: the school types
    if vowels == 0 || RUSSIAN_LETTERS.contains(&w) || l.len() > 3 && w.ends_with("ОУ") {
        return names(0);
    }
    // ОМСК, ЕЙСК are towns
    if shouted || l.len() > 3 && w.ends_with("СК") {
        return None;
    }
    let edge = l.len() >= 3 && vowels == 1 && (vowel(&l[0]) || vowel(&l[l.len() - 1])) && !matches!(w, "СМИ" | "СКА" | "ГРУ") && !w.contains('Ё');
    // АН: "ан" is a word, but not one that is written in capitals
    if w == "АН" || edge && !is_word(&w.to_lowercase()) {
        return names(0);
    }
    None
}

/// Eastern Armenian capitals read letter by letter, a consonant with ը: ԱՄՆ ամընը, ԽՍՀՄ խըսըհըմ (YSU Bulletin), ԵՊՀ եպըհը, ԵՄ եմը, ԱԱԿ աակը. `None` for one that
/// reads as a word (ՄԱԿ, ՆԱՏՕ) or ends like one (ԵՐԲ).
fn armenian_acronym(l: &[char], shouted: bool) -> Option<String> {
    let vowel = |k: usize| l.get(k).is_some_and(|c| "ԱԵԷԸԻՈՒՕ".contains(*c));
    let n = l.len();
    if !l.iter().all(|c| ('Ա'..='Ֆ').contains(c)) {
        return None;
    }
    let vowelless = !(0..n).any(vowel);
    // a word may end in a fricative and a stop (ԱԶԳ, ԱԽՏ, ՈՒԽՏ), also after ր, ն, ղ, յ, վ
    let coda = "ԶԽՍՇԺ".contains(l[n - 2]) && "ԳԿՔՏԴԹՊԲՓ".contains(l[n - 1]);
    let cluster = !vowel(n - 1) && !vowel(n - 2) && !"ՐՆՂՅՎ".contains(l[n - 2]) && !coda;
    // of two letters only ԵՄ: ՈՉ, ԵՍ, ԻՄ are words in capitals
    let named_end = matches!(l, ['Ե', 'Մ']) || n == 3 && vowel(0) && vowel(1) && !vowel(2);
    if !vowelless && (shouted || !cluster && !named_end) {
        return None;
    }
    let bare_end = matches!(l, ['Խ' | 'Ս', 'Ս', 'Հ', 'Մ']);
    // without a vowel the reader names the letters itself (ՀՀ հըհը)
    if vowelless && !bare_end {
        return None;
    }
    Some((0..n).map(|k| format!("{}{}", l[k].to_lowercase(), if vowel(k) || vowel(k + 1) || bare_end && k + 1 == n { "" } else { "ը" })).collect())
}

/// Letter names of the Bulgarian, Macedonian and Serbian alphabets, as acronyms are read (МВР `ме-ве-ре`, ДСС `де-ес-ес`).
/// The accent keeps those spelled like a clitic (`се`, `не`) stressed.
fn balkan_letter(c: char, lang: Lang) -> Option<&'static str> {
    let sr = matches!(lang, Lang::Sr | Lang::Hr | Lang::Bs);
    // the Macedonian consonants are named with a schwa: ДДВ дъ дъ въ, ОН о нъ
    if lang == Lang::Mk {
        return Some(match c {
            'А' => "а́", 'Е' => "е́", 'И' => "и́", 'О' => "о́", 'У' => "у́",
            'Б' => "бъ́", 'В' => "въ́", 'Г' => "гъ́", 'Д' => "дъ́", 'Ѓ' => "ѓъ́", 'Ж' => "жъ́", 'З' => "зъ́", 'Ѕ' => "ѕъ́", 'Ј' => "јъ́", 'К' => "къ́", 'Л' => "лъ́",
            'Љ' => "љъ́", 'М' => "мъ́", 'Н' => "нъ́", 'Њ' => "њъ́", 'П' => "пъ́", 'Р' => "ръ́", 'С' => "съ́", 'Т' => "тъ́", 'Ќ' => "ќъ́", 'Ф' => "фъ́", 'Х' => "хъ́",
            'Ц' => "цъ́", 'Ч' => "чъ́", 'Џ' => "џъ́", 'Ш' => "шъ́",
            _ => return None,
        });
    }
    Some(match c {
        'А' => "а́", 'Б' => "бе́", 'В' => "ве́", 'Г' => "ге́", 'Д' => "де́", 'Е' => "е́", 'Ж' => "же́", 'З' => "зе́", 'И' => "и́", 'К' => "ка́",
        'Л' => if sr { "ел" } else { "ле́" }, 'М' => if sr { "ем" } else { "ме́" }, 'Н' => if sr { "ен" } else { "не́" }, 'О' => "о́", 'П' => "пе́",
        'Р' => if sr { "ер" } else { "ре́" }, 'С' => if sr { "ес" } else { "се́" }, 'Т' => "те́", 'У' => "у́", 'Ф' => if sr { "еф" } else { "фе́" },
        'Х' => "ха́", 'Ц' => "це́", 'Ч' => "че́", 'Ш' => if sr { "еш" } else { "ше́" },
        'Й' if lang == Lang::Bg => "йе́", 'Щ' if lang == Lang::Bg => "ще́", 'Ъ' if lang == Lang::Bg => "ъ́", 'Ю' if lang == Lang::Bg => "ю́",
        'Я' if lang == Lang::Bg => "я́",
        'Ј' => "је́", 'Љ' => "ље́", 'Њ' => "ње́", 'Џ' => "џе́", 'Ђ' if sr => "ђе́", 'Ћ' if sr => "ће́",
        _ => return None,
    })
}

/// Names of the Belarusian and the Mongolian consonants (бэ, вэ, ... эл, эм); `None` for a vowel.
fn be_letter(c: char) -> Option<&'static str> {
    Some(match c {
        'Б' => "бэ", 'В' => "вэ", 'Г' => "гэ", 'Д' => "дэ", 'Ж' => "жэ", 'З' => "зэ", 'К' => "ка", 'Л' => "эл", 'М' => "эм", 'Н' => "эн", 'П' => "пэ", 'Р' => "эр",
        'С' => "эс", 'Т' => "тэ", 'Ф' => "эф", 'Х' => "ха", 'Ц' => "цэ", 'Ч' => "чэ", 'Ш' => "ша",
        _ => return None,
    })
}

fn cyrillic_letter(c: char, uk: bool) -> Option<&'static str> {
    Some(match c {
        'А' => "а", 'Б' => if uk { "бе" } else { "бэ" }, 'В' => if uk { "ве" } else { "вэ" }, 'Г' => if uk { "ге" } else { "гэ" },
        'Д' => if uk { "де" } else { "дэ" }, 'Е' => "е", 'Ж' => if uk { "же" } else { "жэ" }, 'З' => if uk { "зе" } else { "зэ" }, 'И' => "и",
        'К' => "ка", 'Л' => if uk { "ел" } else { "эл" }, 'М' => if uk { "ем" } else { "эм" }, 'Н' => if uk { "ен" } else { "эн" },
        'О' => "о", 'П' => if uk { "пе" } else { "пэ" }, 'Р' => if uk { "ер" } else { "эр" }, 'С' => if uk { "ес" } else { "эс" }, 'Т' => if uk { "те" } else { "тэ" }, 'У' => "у",
        'Ф' => if uk { "еф" } else { "эф" }, 'Х' => "ха", 'Ц' => if uk { "це" } else { "цэ" }, 'Ч' => if uk { "че" } else { "чэ" }, 'Ш' => "ша", 'Щ' => "ща", 'Ю' => "ю", 'Я' => "я",
        'Ы' if !uk => "ы", 'Э' if !uk => "э", 'Ё' if !uk => "ё", 'Й' if !uk => "и краткое",
        'Ґ' if uk => "ґе", 'Є' if uk => "є", 'І' if uk => "і", 'Ї' if uk => "ї", 'Й' if uk => "йот",
        _ => return None,
    })
}

/// Replace the Cyrillic acronyms of a ru/uk line by their letter names (see `cyrillic_acronym`). A line with no
/// lower-case letter is shouted text: only vowelless tokens are spelled. A token joined to a hyphen/apostrophe is
/// left alone.
pub fn spell_cyrillic_acronyms(text: &str, lang: Lang) -> std::borrow::Cow<'_, str> {
    spell_acronyms(text, lang, &|w, shouted| cyrillic_acronym(w, lang, shouted))
}

/// [`spell_cyrillic_acronyms`] for Russian; `is_word` tells a word of the language, in small letters, from an acronym.
pub(crate) fn spell_russian_acronyms<'a>(text: &'a str, is_word: &dyn Fn(&str) -> bool) -> std::borrow::Cow<'a, str> {
    spell_acronyms(text, Lang::Ru, &|w, shouted| {
        let l: Vec<char> = crate::chars::vec(&w);
        if (2..=5).contains(&l.len()) { russian_acronym(w, &l, shouted, is_word) } else { None }
    })
}

fn spell_acronyms<'a>(text: &'a str, lang: Lang, read: &dyn Fn(&str, bool) -> Option<String>) -> std::borrow::Cow<'a, str> {
    // an acronym starts with two capitals
    let capital = |c: char| matches!(c, '\u{0400}'..='\u{042F}') || c > '\u{045F}' && c.is_uppercase();
    let mut before = false;
    if !text.chars().any(|c| std::mem::replace(&mut before, capital(c)) && before) {
        return text.into();
    }
    // (ru: a line of one or two words is no shouting: ОВД, ОМВД РОССИИ)
    let shouted = !text.chars().any(|c| c.is_lowercase()) && (lang != Lang::Ru || text.split_whitespace().nth(2).is_some());
    let chars: Vec<char> = crate::chars::vec(&text);
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        if !crate::chars::letter(chars[i]) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let st = i;
        while i < chars.len() && crate::chars::letter(chars[i]) {
            i += 1;
        }
        let w: String = chars[st..i].iter().collect();
        let joined = |k: Option<&char>| k.is_some_and(|c| matches!(c, '-' | '\'' | '’' | '‐' | '_'));
        // СБУ-шник is left alone, a case ending after the hyphen (НПВС-ом, МВР-то) is not
        let ending = lang != Lang::Ru && chars.get(i) == Some(&'-') && {
            let n = chars[i + 1..].iter().take_while(|c| c.is_alphabetic()).count();
            (1..=3).contains(&n) && chars[i + 1..i + 1 + n].iter().all(|c| c.is_lowercase()) && !joined(chars.get(i + 1 + n))
        };
        // ТВ-программа, ДНК-тест: two words
        let first = lang == Lang::Ru && chars.get(i) == Some(&'-') && chars[i + 1..].iter().take_while(|c| c.is_lowercase()).count() > 2;
        let spelled = if w.chars().all(|c| c.is_uppercase()) && !joined(st.checked_sub(1).and_then(|k| chars.get(k))) && (ending || first || !joined(chars.get(i))) {
            read(&w, shouted)
        } else {
            None
        };
        if ending && spelled.is_some() {
            // the ending joins the last letter name
            i += 1;
        }
        out.push_str(&spelled.unwrap_or(w));
    }
    out.into()
}

#[cfg(test)]
mod tests {
    #[test]
    fn kazakh_and_armenian_letter_names() {
        use crate::Lang::{Hy, Kk};
        for (w, l, p) in [
            ("ЖШС", Kk, Some("жы шы сы")), ("ТМК", Kk, Some("ты мы кі")), ("БАҚ", Kk, None), ("ХХ", Kk, None),
            ("ԱՄՆ", Hy, Some("ամընը")), ("ԽՍՀՄ", Hy, Some("խըսըհըմ")), ("ԵՊՀ", Hy, Some("եպըհը")), ("ԵՄ", Hy, Some("եմը")),
            ("ՄԱԿ", Hy, None), ("ՆԱՏՕ", Hy, None), ("ԵՐԲ", Hy, None), ("ԱԶԳ", Hy, None), ("ՈՒԽՏ", Hy, None),
        ] {
            assert_eq!(super::cyrillic_acronym(w, l, false).as_deref(), p, "{w}");
        }
    }

    /// What stands between two places of this file.
    fn source(from: &str, to: &str) -> &'static str {
        let s = include_str!("spell.rs");
        let s = &s[s.find(from).unwrap()..];
        &s[..s.find(to).unwrap()]
    }

    fn quoted(s: &str) -> Vec<&str> {
        s.split('"').skip(1).step_by(2).collect()
    }

    /// `small_capitals` looks only at words of three or four small letters in the languages it names, `no_stop` only at two words: an entry of
    /// another length, language or word would never be read.
    #[test]
    fn every_entry_in_small_letters_is_read() {
        let mut found = 0;
        let full = quoted(source("Some(match (w, c) {", "_ => return None"));
        for lang in crate::Lang::ALL.iter().copied().filter(|l| l.implemented()) {
            let c = lang.code().split('-').next().unwrap();
            for w in super::own_small(c) {
                assert_eq!(super::small_capitals(&format!("a {w}, b"), lang), Some(format!("a {}, b", w.to_uppercase())), "{c}");
                found += 1;
            }
            for w in full.iter().filter(|w| super::no_stop(w, c).is_some()) {
                assert_eq!(super::small_capitals(&format!("a {w}, b"), lang), Some(format!("a {}, b", super::no_stop(w, c).unwrap())), "{c}");
                found += 1;
            }
        }
        // the entries as they are written: each (word, languages) of the one and each word of the other function
        let rows = source("Some(match (w, c) {", "_ => return None").lines().filter(|l| l.contains("=>"));
        let entries: usize = rows.map(|l| quoted(l.split("=>").next().unwrap()).len() - 1).sum();
        let own = source("fn own_small(", "_ => &[]").lines().filter_map(|l| l.split_once("=>")).map(|l| quoted(l.1).len()).sum::<usize>();
        assert!(own > 0 && entries > 0 && found >= own + entries, "{found} of {own} + {entries}");
    }

    /// `is_spelled` says no to every word without a capital before it asks the lists: no entry may have none.
    #[test]
    fn every_spelled_entry_is_found() {
        let words: Vec<&str> = quoted(source("fn said_by_letter(", "common || list")).into_iter().chain(quoted(source("Some(match (lang, w) {", "_ => return None"))).chain(super::NL_BY_LETTER.iter().copied()).collect();
        let mut found = 0;
        for lang in crate::Lang::ALL.iter().copied() {
            for w in &words {
                if super::said_by_letter(w, lang) || super::fixed(w, lang).is_some() {
                    assert!(super::is_spelled(w, lang), "{w} {}", lang.code());
                    found += 1;
                }
            }
        }
        assert!(found > 100, "{found}");
    }
}
