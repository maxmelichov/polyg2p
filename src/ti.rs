//! Tigrinya grapheme-to-phoneme: Ge'ez script (fidel) to IPA. Rules only.
//!
//! The script, the punctuation pass and the sentence pass are Amharic's ([`crate::am`]); what differs is
//! the reading of a few rows and the first order:
//!
//! * `ሐ` is `ħ`, `ዐ` is `ʕ` (a consonant here, not a vowel carrier), `ኸ ዀ` are `x xʷ`, `ቐ ቘ` are `xʼ xʼʷ`
//!   (`ʷ` before `ʼ`, the order the trained Amharic `kʼʷ` has); `ኀ` stays `h`. The letter table agrees with
//! * The first order is `ɐ`, and no guttural takes `a` there: `አ` `ʔɐ`, `ኣ` `ʔa`, `ሐ` `ħɐ`, `ዐ` `ʕɐ`.
//! * A word does not start with a vowel: the glottal stop is written word-initially too, and a final bare
//!   `እ` after a vowel is `ʔ` only.
//! * The sixth-order `ɨ` is placed by the syllabification of `am.rs`, with the Tigrinya suffix set: only `-ን`
//!   and `-ም` (`n m`) never close a final cluster, and a guttural (`h ħ ʕ ʔ`) opens none. The Amharic
//!   cluster word list and the perfective endings do not apply and are not carried over.
//! * `STEMS` keeps three stems whose `ɨ` stands next to a long consonant the script does not write.
//!
//! Gemination is not written in fidel. It is predicted for the forms of listed verb roots ([`crate::eth_verbs`]), and for
//! nouns, adjectives and endings by rule ([`regular`]) or list ([`noun`]). `POLYG2P_TI_GEM=0` switches it off. Spirantisation of `k`/`q` after a vowel is not written either and not predicted. ASCII
//! digits and Ethiopic numerals are read as Tigrinya number words ([`cardinal`]) and `%` `$` `€` `£` `°` as
//! words; other symbols are not read.

use crate::am;
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ነጥቢ";
pub const LETTERS: Option<&[&str; 26]> = None;

/// One fidel as (consonant, labialized, vowel), Tigrinya reading. Built on [`am::fidel`]: the rows and
/// the orders that differ are rewritten, everything else is Amharic's table.
pub fn fidel(ch: char) -> Option<(&'static str, bool, &'static str)> {
    let (c, lab, v) = am::fidel(ch)?;
    let r = ch as u32 & !7;
    let c = match r {
        0x1210 => "ħ",
        0x12B8 => "x",
        0x1250 => "xʼ",
        0x1258 => "xʼʷ",
        0x12C0 => "xʷ",
        0x12D0 => "ʕ",
        _ => c,
    };
    // first order ɐ everywhere (am has ə, and a for the gutturals)
    let v = if v == "ə" || (v == "a" && ch as u32 & 7 == 0 && ch != 'ፘ') { "ɐ" } else { v };
    Some((c, lab, v))
}

fn is_vowel(p: &str) -> bool {
    matches!(p, "ɐ" | "u" | "i" | "a" | "e" | "ɨ" | "o")
}

/// One-letter proclitics (and / negative, in, of / that, as, that), used for [`STEMS`].
const PROCLITICS: [(char, &str); 5] = [('ን', "nɨ"), ('ብ', "bɨ"), ('ዝ', "zɨ"), ('ከ', "kɐ"), ('ዘ', "zɐ")];

/// Stems read as listed when one of the letters in `.1` follows: (letters, next letter, phonemes, also after a proclitic). `ክልተ` *two*, `ሽድሽተ` *six* (`ʃɨdːɨʃtɐ`),
/// `ኤርትራ` Eritrea (`ʔerɨtra`).
const STEMS: [(&str, &str, &[&str], bool); 4] = [
    ("ክል", "ተቲታቴ", &["k", "ɨ", "l", "ɨ"], true),
    ("ሽድሽ", "ተቲታ", &["ʃ", "ɨ", "d", "ɨ", "ʃ"], true),
    ("ኤር", "ት", &["ʔ", "e", "r", "ɨ"], false),
    ("ንእ", "ሽ", &["n", "ɨ", "ʔ", "ɨ"], true),
];

fn starts(w: &[char], p: &str) -> bool {
    let mut n = 0;
    p.chars().all(|c| {
        n += 1;
        w.get(n - 1) == Some(&c)
    })
}

/// The [`STEMS`] entry the word starts with, with or without a proclitic: (letters consumed, phonemes).
fn stem(w: &[char]) -> (usize, Vec<&'static str>) {
    let procl = std::iter::once(None).chain(PROCLITICS.iter().map(Some));
    for p in procl {
        let skip = usize::from(p.is_some());
        if p.is_some_and(|(c, _)| w.first() != Some(c)) {
            continue;
        }
        for (s, next, ph, proclitic) in STEMS {
            let k = skip + s.chars().count();
            if (proclitic || skip == 0) && starts(&w[skip..], s) && w.get(k).is_some_and(|c| next.contains(*c)) {
                let mut out = Vec::with_capacity(ph.len() + 2);
                if let Some((_, pre)) = p {
                    out.push(*pre);
                    // hiatus after the proclitic: በአምስት bɐʔamɨst
                    if is_vowel(ph[0]) {
                        out.push("ʔ");
                    }
                }
                out.extend_from_slice(ph);
                return (k, out);
            }
        }
    }
    (0, Vec::new())
}

fn sonority(c: &str) -> u8 {
    match c.trim_end_matches('ʷ') {
        "w" | "j" => 4,
        "l" | "r" => 3,
        "m" | "n" | "ɲ" | "ŋ" => 2,
        _ => 1,
    }
}

/// May the word end in the cluster `c1 c2` by sonority alone (as in `am.rs`)? A guttural does not open one.
fn coda_ok(c1: &str, c2: &str) -> bool {
    if matches!(c2, "n" | "m" | "x" | "ʃ" | "tʃ" | "ħ" | "ʕ" | "ʔ" | "xʼ" | "sʼ" | "z") || c1 == c2 || matches!(c1, "h" | "ħ" | "ʕ" | "ʔ") {
        return false;
    }
    // ድርጅት dɨrdʒɨt
    if matches!(c1, "dʒ" | "tʃ" | "tʃʼ") {
        return false;
    }
    if matches!((c1, c2), ("t", "ʃ") | ("d", "ʒ") | ("d", "z") | ("t", "s")) {
        return false;
    }
    let (s1, s2) = (sonority(c1), sonority(c2));
    if s2 > 1 { s1 > s2 } else { s1 >= s2 }
}

/// A proclitic written against the digits that follow it (`ብ13`, `ን2`) is a word of its own after tokenizing and
/// keeps its vowel (`bɨ`); the same letter after the digits (`5ን`, the coordinating suffix) does not.
pub fn proclitic(w: &str) -> Option<&'static str> {
    let mut cs = w.chars();
    let c = cs.next()?;
    if cs.next().is_some() {
        return None;
    }
    PROCLITICS.iter().find(|(k, _)| *k == c).map(|(_, p)| *p)
}

/// Conjunctions and prepositions written together with the relative verb (ከምዘሎ, ስለዘለዎ, ኣብዘሎ).
const JOINED: [&str; 15] = ["ከም", "ስለ", "እንተ", "ኣብ", "ካብ", "ናብ", "ናይ", "ምስ", "ክሳብ", "እን", "ነቲ", "እቲ", "ብ", "ን", "እና"];

/// The word without a conjunction or preposition of [`JOINED`]: how many letters it has.
fn joined(l: &[char]) -> usize {
    JOINED.iter().filter(|p| starts(l, p)).map(|p| p.chars().count()).max().unwrap_or(0)
}

/// There is (ኣሎ ʔalːo, ዘሎ), have (ኣሎኒ ʔalːonːi, ዘለዎ zɐlːɐwːo) and have not (የብሉን jɐbɨlːun, ዘይብሉ). The object ending is long after the
/// singular, as in the tables of the grammar (*’allonni, ’allokka, ’allowwo*); ኣሎና is also *we are* and stays short.
fn have(l: &[char]) -> Option<Vec<usize>> {
    have_at(l, 0).or_else(|| have_at(l, joined(l))).or_else(|| (l.first() == Some(&'ዘ')).then(|| have_at(l, 1)).flatten())
}

fn have_at(l: &[char], o: usize) -> Option<Vec<usize>> {
    let l = &l[o..];
    let text: String = l.iter().collect();
    if let Some(r) = ["የብ", "ዘይብ"].iter().find_map(|p| text.strip_prefix(p).map(|r| (p.chars().count(), r))) {
        // the preposition is l with the ending: -llu, -lla, -llom, -lläy, but -lka, -lna
        return matches!(r.1.trim_end_matches('ን'), "ሉ" | "ላ" | "ሎም" | "ለ" | "ለይ").then(|| vec![o + r.0]);
    }
    if l.len() < 2 || !matches!(l[0], 'ኣ' | 'ዘ' | 'ከ' | 'የ') || !(matches!(l[1], 'ሎ' | 'ላ') || l[1] == 'ለ' && (l.len() >= 3 || l[0] == 'ዘ')) {
        return None;
    }
    let rest: String = l[2..].iter().collect();
    let rest = if rest.chars().count() > 1 { rest.strip_suffix('ን').filter(|r| !matches!(*r, "ክ" | "ኽ" | "ወ")).unwrap_or(&rest) } else { &rest };
    match rest {
        "" | "ን" | "ው" | "ዉ" | "ኹ" | "ኻ" | "ኺ" | "ኹም" | "ኽን" | "ና" | "ዉኒ" | "ዋኒ" | "ምን" | "ት" => Some(vec![o + 1]),
        "ዋ" | "ዎ" | "ዎም" | "ወን" | "ኒ" | "ካ" | "ኪ" | "ኩም" | "ክን" => Some(vec![o + 1, o + 2]),
        "ትኒ" => Some(vec![o + 1, o + 3]),
        "ካዮ" | "ናዮ" | "ካያ" | "ናያ" => Some(vec![o + 1, o + 3]),
        _ => None,
    }
}

/// Roots of adjectives with the masculine `CɐCːiC`, the feminine `CɐCːaC` and the plural `CɐCːɐCti` (ጸሊም ጸላም ጸለምቲ), by the letters without vowel.
const ADJECTIVES: &str = "ንውሕ ጽልም ሕጽር ሕድስ ክብድ ቅጥን ቅይሕ ዕምቅ";
/// Words of the shape `CɐCiC` that are no adjectives: names, loans and nouns.
const NOT_ADJECTIVES: [&str; 24] = ["መሪሕ", "ዓቢይ", "ገዲም", "ደጊም", "ዓሚል", "ኣሚር", "ኣሲድ", "ተኒስ", "ሓፊዝ", "ሰቲት", "ነቢት", "ዓዲን", "ዘቢብ", "ሸሪፍ", "ሓሺሽ", "ረሺድ", "ሓዲድ", "ወኒን", "በኒን", "ከሪም", "ሰሊም", "ጀሚል", "ሓሊም", "በጺሕ"];

/// The sixth-order letter of the row of `c`, `ኸ ቐ` and the labialized rows as `k kʼ`.
fn plain(c: char) -> char {
    let r = c as u32 & !7;
    let r = match r {
        0x12B8 | 0x12B0 | 0x12C0 => 0x12A8,
        0x1250 | 0x1248 | 0x1258 => 0x1240,
        0x1340 => 0x1338,
        _ => r,
    };
    char::from_u32(r + 5).unwrap_or(c)
}

fn vowel_of(c: char) -> &'static str {
    fidel(c).map_or("-", |f| f.2)
}

/// The vowel of the first order: `a` after a guttural.
fn first_order(c: char) -> bool {
    vowel_of(c) == "ɐ" || vowel_of(c) == "a" && matches!(c as u32 & !7, 0x1200 | 0x1210 | 0x12A0 | 0x12D0)
}

/// Short nouns with a long second consonant: son (grammar), heart, law. The endings of possession follow (ልቦም lɨbːom).
const SHORT_NOUNS: &[&str] = &["ወድ", "ልብ", "ሕግ"];

const NOUNS: &[(&str, usize)] = &[
    ("ሓሙሽተ", 1), ("ሽድሽተ", 1), ("ክልተ", 2), ("ሕማቕ", 1), ("ቀዳማይ", 1), ("ለካቲት", 1), ("ዓሻ", 1), ("ዱባ", 1), ("ድንሽ", 1), ("ሕልና", 1), ("ፍልስፍና", 4),
];

fn adjectives() -> impl Iterator<Item = &'static str> {
    let mut roots = vec![ADJECTIVES];
    // HornMorpho only: begin
    roots.push(HM_ADJECTIVES);
    // HornMorpho only: end
    roots.into_iter().flat_map(|r| r.split(' '))
}

// HornMorpho only: begin
// Only the output of HornMorpho (GPL-3.0) has these long consonants; no code, list or file of it is copied. Every part stands between the lines "begin" and "end": deleting those ranges removes all of it.
const HM_ADJECTIVES: &str = "ስፍሕ ቅልል ሕድሽ ግዝፍ ትርር ርዝን ርቅቅ ብርክ ግፍሕ ፍክስ ብልሕ ጭክን ልብም ስንይ ርግድ";
const HM_SHORT_NOUNS: &[&str] = &["ደቅ", "ዓድ", "ሓቅ", "ጐን", "ጎን"];
const HM_NOUNS: &[(&str, usize)] = &[
    ("ሽልማት", 1), ("እኳ", 1), ("ትካል", 1), ("ሕዳር", 1), ("ጉጅለ", 1), ("ውድብ", 1), ("ውጥን", 1), ("ክትዕ", 1), ("ንጽል", 1), ("መኪና", 1), ("ግዲ", 1), ("ቅዲ", 1), ("ጕዳይ", 1), ("ጉዳይ", 1),
    ("ግዳይ", 1), ("ጸጋ", 1), ("ሽጋራ", 1), ("ወተሃደር", 1), ("ጫማ", 1), ("ዳኛ", 1), ("ጫካ", 1), ("ፍጻሜ", 1), ("ውሳኔ", 1), ("ግዴታ", 1), ("በጃኻ", 1), ("በጃኹም", 1), ("ካራ", 1), ("ሽታ", 1),
    ("ሓጂ", 1), ("ምምሕዳር", 1), ("ትሕትና", 3), ("ቅሳነት", 2), ("ዓባይ", 1),
];
const HM_WORDS: &[(&str, usize)] = &[("በጊዕ", 1), ("ግና", 1), ("ግቡእ", 1), ("ጭቡጥ", 1)];

/// While (እናበለ ʔɨnːabɐlɐ), the manner noun (ኣዘራርባ ʔazːɐrarɨba), the infinitives of tɐ- verbs, whose t is one with the next consonant
/// (ምስግጋር mɨsːɨɡɨɡar) or long before a guttural (ምትሕግጋዝ mɨtːɨħɨɡɡaz), and the noun of mutual doing (ዝርርብ zɨrɨrːɨb).
fn hm_regular(l: &[char], m: &mut Vec<usize>) {
    let n = l.len();
    let bare = |i: usize| vowel_of(l[i]).is_empty();
    // while: እናበለ ʔɨnːabɐlɐ
    if n >= 4 && l.starts_with(&['እ', 'ና']) {
        m.push(1);
    }
    if n >= 5 && l[0] == 'ኣ' && first_order(l[1]) && vowel_of(l[2]) == "a" && bare(3) && vowel_of(l[4]) == "a" && n <= 6 && (plain(l[2]) == plain(l[3]) || plain(l[2]) == plain(l[4])) {
        m.push(1);
    }
    // infinitives of tɐ- verbs, whose t is one with the next consonant (ምስግጋር mɨsːɨɡɨɡar) or long before a guttural (ምትሕግጋዝ mɨtːɨħɨɡɡaz),
    // and the noun of mutual doing (ዝርርብ zɨrɨrːɨb)
    for o in 0..=usize::from(matches!(l[0], 'ብ' | 'ን')) {
        let w = &l[o..];
        let e = if w.last() == Some(&'ን') { w.len() - 1 } else { w.len() };
        if e >= 5 && w[0] == 'ም' && bare(o + 1) && bare(o + 2) {
            let guttural = matches!(w[2] as u32 & !7, 0x1200 | 0x1210 | 0x12A0 | 0x12D0);
            if w[1] == 'ት' && guttural && bare(o + 3) || vowel_of(w[3]) == "a" && plain(w[2]) == plain(w[3]) {
                m.push(o + 1);
            }
        }
        if e == 4 && (0..4).all(|i| bare(o + i)) && plain(w[1]) == plain(w[2]) && plain(w[1]) != 'ም' {
            m.push(o + 2);
        }
    }
    if n >= 5 && l[0] == 'ኣ' && l[1] == 'ተ' && matches!(l[2] as u32 & !7, 0x1200 | 0x1210 | 0x12A0 | 0x12D0) {
        m.push(1);
    }
}
// HornMorpho only: end

/// What may follow a noun: and, possessive endings, the plural.
const NOUN_ENDINGS: &str = " ን ና ይ ኡ ኣ ኦ ኦም ኤን ኻ ኺ ኹም ኽን ታት ታትን ነት ውን ናን ኡን ኣን ኦምን ዊ";

type Lists = (Vec<&'static str>, Vec<(&'static str, usize)>);

fn noun_lists() -> &'static Lists {
    static L: std::sync::OnceLock<Lists> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let mut lists = (SHORT_NOUNS.to_vec(), NOUNS.to_vec());
        // HornMorpho only: begin
        lists.0.extend(HM_SHORT_NOUNS);
        lists.1.extend(HM_NOUNS);
        // HornMorpho only: end
        lists
    })
}

fn noun(l: &[char]) -> Option<usize> {
    let (short, nouns) = noun_lists();
    let end = |rest: &[char]| {
        let r: String = rest.iter().collect();
        NOUN_ENDINGS.split(' ').any(|e| e == r)
    };
    let at = |l: &[char]| {
        if l.len() >= 2 && l.len() <= 5 && short.iter().any(|s| s.chars().zip(l).all(|(a, &b)| a == plain(b) || a == b) && l[0] == s.chars().next().unwrap_or(' ')) {
            let v = vowel_of(l[1]);
            let rest: String = l[2..].iter().collect();
            let ok = match v {
                "i" | "u" | "a" => matches!(rest.as_str(), "" | "ን"),
                "ɐ" => matches!(rest.as_str(), "ይ" | "ን" | "ይን"),
                "o" => matches!(rest.as_str(), "ም" | "ምን"),
                "" => matches!(rest.as_str(), "ና" | "ኻ" | "ኺ" | "ኹም" | "ካ" | "ናን"),
                _ => false,
            };
            if ok {
                return Some(1);
            }
        }
        if matches!(l, ['ኣ', 'ደ' | 'ዲ' | 'ቡ' | 'ቦ', ..]) && l.len() <= 4 && end(&l[2..]) && l != ['ኣ', 'ደ', 'ን'] {
            return Some(1);
        }
        nouns.iter().find(|(w, _)| starts(l, w) && end(&l[w.chars().count()..])).map(|&(_, at)| at)
    };
    let not = l.starts_with(&['ዘ', 'ይ']) && l.len() > 4;
    if not {
        return at(&l[2..]).map(|i| i + 2);
    }
    at(l).or_else(|| (l.len() > 2 && matches!(l[0], 'ብ' | 'ን' | 'ዝ')).then(|| at(&l[1..])).flatten().map(|i| i + 1))
}

/// Long consonants of regular nouns, adjectives and endings:
/// -ነት (ሓርነት ħarɨnːɐt), -ኛ (ሓደገኛ ħadɐɡɐɲːa), the plural -ውቲ (ገዛውቲ ɡɐzawɨtːi), adjectives (ጸሊም ጸላም ጸለምቲ)
/// and the object ending after a singular verb (ኢሉኒ ʔilunːi, በለትኒ, ፈለጥካዮ).
fn regular(l: &[char]) -> Vec<usize> {
    let mut m = Vec::new();
    let n = l.len();
    if n < 3 {
        return m;
    }
    let bare = |i: usize| vowel_of(l[i]).is_empty();
    let text: String = l.iter().collect();
    m.extend((2..n).filter(|&i| l[i] == 'ኛ'));
    // the noun without -ን and -ታት; the n of a root in -n is not the ending (እምነት, ድሕነት)
    let end = if n > 3 && l[n - 1] == 'ን' { n - 1 } else { n };
    let end = if end > 4 && l[end - 2..end] == ['ታ', 'ት'] { end - 2 } else { end };
    if end >= 4 && l[end - 1] == 'ት' && l[end - 2] == 'ነ' && bare(end - 3) {
        let stem: String = l[..end].iter().collect();
        const ROOT_N: [&str; 11] = ["ዓይነት", "እምነት", "ድሕነት", "ጽዕነት", "ፍጥነት", "ስእነት", "ኢንተርነት", "ኣይነት", "ዕዉነት", "ቅጥነት", "ህድነት"];
        let is = |s: &str| ROOT_N.contains(&s);
        if !is(&stem) && !["ብ", "ን", "ናይ", "ካብ", "ከም", "ዘይ", "ስለ"].iter().any(|p| stem.strip_prefix(p).is_some_and(is)) {
            m.push(end - 2);
        }
    }
    // and with a possessive ending (ሓላፍነቱ)
    if let Some(i) = (3..n.saturating_sub(1)).rev().find(|&i| l[i] == 'ነ' && bare(i - 1)) {
        let tail: String = l[i + 1..].iter().collect();
        if ["ቱ", "ታ", "ቶም", "ተን", "ተይ", "ትና", "ትካ", "ትኩም", "ቱን", "ታን", "ቶምን", "ትናን"].contains(&tail.as_str()) && !(i == 2 && bare(1) && bare(0)) && !text.contains("ይነ") {
            m.push(i);
        }
    }
    if end >= 4 && l[end - 1] == 'ቲ' && l[end - 2] == 'ው' && vowel_of(l[end - 3]) == "a" {
        m.push(end - 1);
    }
    // adjectives, also behind ብ (ብቐሊሉ easily) and ን
    for o in 0..=usize::from(n > 3 && matches!(l[0], 'ብ' | 'ን')) {
        let w = &l[o..];
        let k = w.len();
        if k < 3 || !first_order(w[0]) || matches!(w[1] as u32 & !7, 0x1200 | 0x1210 | 0x12A0 | 0x12D0) {
            continue;
        }
        let listed = || {
            let r: String = w[..3].iter().map(|&c| plain(c)).collect();
            adjectives().any(|a| a == r)
        };
        let (v1, v2) = (vowel_of(w[1]), vowel_of(w[2]));
        let word: String = w.iter().collect();
        let tail: String = w[3..].iter().collect();
        let long = match (v1, v2, tail.as_str()) {
            ("i", "", "") => !NOT_ADJECTIVES.contains(&word.as_str()),
            ("i", "", "ን") => listed(),
            ("i", "u" | "a" | "o", "" | "ን" | "ት" | "ም") => o == 1 && listed(),
            ("a", "", "" | "ን") | ("a" | "ɐ", "", "ቲ" | "ቲን") => listed(),
            _ => false,
        };
        if long {
            m.push(o + 1);
        }
    }
    // HornMorpho only: begin
    hm_regular(l, &mut m);
    // HornMorpho only: end
    // object endings
    if n >= 3 {
        let (a, b, c) = (l[n - 3], l[n - 2], l[n - 1]);
        let heavy = match c {
            'ኒ' => matches!(b, 'ካ' | 'ኪ' | 'ኻ' | 'ኺ') || b == 'ት' && first_order(a) && n >= 4 || vowel_of(b) == "u" && matches!(vowel_of(a), "i") || vowel_of(b) == "u" && a == 'ይ' || first_order(b) && (l[0] != 'መ' || text == "መስለኒ"),
            'ዎ' | 'ዋ' => vowel_of(b) == "u" && (vowel_of(a) == "i" || a == 'ይ'),
            'ዮ' | 'ያ' => matches!(b, 'ካ' | 'ኪ' | 'ኻ' | 'ኺ') && n >= 4 && bare(n - 3),
            _ => false,
        };
        if heavy {
            m.push(n - 1);
        }
    }
    m
}

/// The long letter of a grammatical word or an everyday noun. The copula (እዩ ʔɨjːu), he, she, they (ንሱ nɨsːu), all (ኩሎም kulːom) and the nouns below, bare or after a proclitic.
fn closed_class(l: &[char]) -> Option<usize> {
    const WORDS: &[(&str, usize)] = &[
        ("እዩ", 1), ("እያ", 1), ("እዮም", 1), ("እየን", 1), ("እየ", 1),
        ("ንሱ", 1), ("ንሳ", 1), ("ንሶም", 1), ("ንሰን", 1),
        ("ኩሉ", 1), ("ኩላ", 1), ("ኩሎም", 1), ("ኩለን", 1), ("ኩሉም", 1), ("ኩልና", 1), ("ኩሉኹም", 1), ("ኣዶ", 1),
        ("ሕዚ", 1), ("ሓቂ", 1), ("ደቂ", 1), ("ወዲ", 1), ("ዓዲ", 1), ("ልቢ", 1), ("ሕጊ", 1),
        ("ሕጋዊ", 1), ("ክሲ", 1), ("ደገ", 1), ("መገዲ", 2), ("ጉዳይ", 1), ("ክልል", 1), ("ውሱን", 1), ("ውድድር", 2), ("ፍልልይ", 2), ("ምልክት", 2), ("ምልክታት", 2),
    ];
    // you and they, polite and plural, as the table of the pronouns: nǝssǝxa, nǝssatom
    if matches!(l, ['ን', 'ስ', 'ኻ' | 'ኺ'] | ['ን', 'ስ', 'ኹ', 'ም'] | ['ን', 'ስ', 'ኽ', 'ን'] | ['ን', 'ስ', 'ኻ', 'ት', 'ኩ' | 'ክ', 'ም' | 'ን'] | ['ን', 'ሳ', 'ቶ', 'ም'] | ['ን', 'ሳ', 'ተ', 'ን']) {
        return Some(1);
    }
    static ALL: std::sync::OnceLock<Vec<(&str, usize)>> = std::sync::OnceLock::new();
    let words = ALL.get_or_init(|| {
        let mut words = WORDS.to_vec();
        // HornMorpho only: begin
        words.extend(HM_WORDS);
        // HornMorpho only: end
        words
    });
    let is = |w: &str, l: &[char]| w.chars().eq(l.iter().copied());
    // all is also written with ኵ, and ኹ ዅ behind a vowel
    let all = |l: &[char], x: &[char]| l.iter().enumerate().map(|(i, &c)| if i == 0 && x.contains(&c) { 'ኩ' } else { c }).collect::<Vec<char>>();
    let find = |l: Vec<char>| words.iter().find(|(w, _)| is(w, &l)).map(|&(_, at)| at);
    let bare = find(all(l, &['ኵ', 'ዅ']));
    let after = || (l.len() > 2).then(|| find(all(&l[1..], &['ኵ', 'ዅ', 'ኹ']))).flatten().map(|at| at + 1);
    // ከልቢ is the dog, not ከ + ልቢ
    if is("ከልቢ", l) {
        return None;
    }
    bare.or_else(|| PROCLITICS.iter().any(|p| l.first() == Some(&p.0)).then(after).flatten())
}

/// The long consonants of a verb form ([`crate::eth_verbs`]); a guttural and a labialized letter are never long.
fn long_letters(letters: &[char], seg: &[(&str, bool, &str)]) -> Vec<bool> {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *OFF.get_or_init(|| std::env::var_os("POLYG2P_TI_GEM").is_some_and(|v| v == "0")) {
        return Vec::new();
    }
    // two, there is, six (kɨlɨtːɐ, ʔalːo, ʃɨdːuʃtɐ)
    let long = [("ክልተ", 2), ("ኣሎ", 1), ("ኣላ", 1), ("ኣለዉ", 1), ("ሽዱሽተ", 1)].into_iter().find_map(|(w, at)| {
        let skip = usize::from(PROCLITICS.iter().any(|p| letters.first() == Some(&p.0)) && letters.len() > w.chars().count());
        w.chars().eq(letters[skip..].iter().copied()).then_some(at + skip)
    });
    if let Some(at) = long {
        return (0..letters.len()).map(|i| i == at).collect();
    }
    if let Some(at) = have(letters) {
        return (0..letters.len()).map(|i| at.contains(&i)).collect();
    }
    if let Some(at) = closed_class(letters).or_else(|| noun(letters)) {
        return (0..letters.len()).map(|i| i == at).collect();
    }
    let verb = crate::eth_verbs::EthVerbs::tigrinya().marks(letters);
    let is_verb = verb.is_some();
    let mut m = verb.unwrap_or_else(|| vec![false; letters.len()]);
    for i in regular(letters) {
        // ኸ and ቐ write a fricative
        m[i] = !matches!(letters[i] as u32 & !7, 0x12B8 | 0x1250 | 0x12C0 | 0x1258);
    }
    for (x, s) in m.iter_mut().zip(seg) {
        *x &= !s.1 && !matches!(s.0, "h" | "ħ" | "ʔ" | "ʕ");
    }
    if let Some(x) = m.first_mut() {
        *x = false;
    }
    // gutturals, kʷ and the fricatives of ኸ and ቐ are never long
    let may = |i: usize| seg.get(i).is_some_and(|s| !s.1 && !matches!(s.0, "h" | "ħ" | "ʔ" | "ʕ")) && !matches!(letters[i] as u32 & !7, 0x12B8 | 0x1250 | 0x12C0 | 0x1258);
    // nor is a consonant that closes a syllable right before the next one (ሕርሻ), which only sounds long
    let bare = |i: usize| seg.get(i).is_some_and(|s| s.2.is_empty());
    let closes = |i: usize| bare(i) && i + 1 < seg.len() && !bare(i + 1) && !(i > 1 && bare(i - 1));
    // a long consonant after one without a vowel brings a vowel in: in verbs (ይርከብ jɨrɨkːɐb), not in nouns (ጽሕፈት sʼɨħfɐt)
    let verbal = is_verb || letters.first().is_some_and(|c| "ይዝዘትክን".contains(*c));
    let parts = |i: usize| !verbal && i > 1 && bare(i - 1);
    // loans and a noun that the recordings mislead on
    if !["ኣራንሺ", "ኣደባባይ", "ኮለጅ", "ክሕደት"].iter().any(|w| w.chars().zip(letters).filter(|(a, b)| a == *b).count() == w.chars().count()) {
        crate::eth_length::mark_tigrinya(letters, is_verb, |i| may(i) && !closes(i) && !parts(i), &mut m);
    }
    m
}

/// Context-free phonemes of one word: its fidel letters as one run (anything else in the token is skipped).
pub fn word(lw: &str) -> String {
    let mut letters: Vec<char> = lw.chars().filter(|&c| fidel(c).is_some()).collect();
    // Ethiopian spelling of ኣብ in, ኣሎ there is, ኣለዎ he has
    if let ['አ', b, rest @ ..] = &letters[..]
        && (*b == 'ብ' && matches!(rest, [] | ['ዚ' | 'ቲ' | 'ታ' | 'ኡ' | 'ኣ'] | ['ቶ', 'ም'] | ['ዚ', 'ኣ']) || matches!(b, 'ሎ' | 'ለ' | 'ላ') && have_at(&[&['ኣ'], &letters[1..]].concat(), 0).is_some()) {
            letters[0] = 'ኣ';
        }
    let seg: Vec<(&str, bool, &str)> = letters.iter().filter_map(|&c| fidel(c)).collect();
    let n = seg.len();
    let bare = |i: usize| seg[i].2.is_empty();
    let long = long_letters(&letters, &seg);
    let g = |i: usize| long.get(i).copied().unwrap_or(false);
    let (mut k0, mut ph) = stem(&letters);
    // a long letter in a listed stem: not that stem
    if (0..k0).any(g) {
        k0 = 0;
        ph.clear();
    }
    // consonants since the last vowel
    let mut coda = u8::from(ph.last().is_some_and(|p| !is_vowel(p)));
    // may the last two consonants end the word as a cluster?
    let fin = n >= 2 && bare(n - 2) && bare(n - 1) && coda_ok(seg[n - 2].0, seg[n - 1].0);
    for i in k0..n {
        let (c, lab, v) = seg[i];
        let last = i + 1 == n;
        if c == "ʔ" && !lab && !v.is_empty() {
            // vowel carrier with a vowel (አ ኡ ኢ ኣ ኤ ኦ): the stop is written word-initially, after a vowel and after a
            // consonant (መልኣኽ mɐlʔax, ሰብኣ sɐbʔa); the sixth-order እ is a bare ʔ like any other bare consonant
            ph.push("ʔ");
            ph.push(v);
            coda = 0;
        } else if !v.is_empty() {
            ph.push(c);
            if lab {
                ph.push("ʷ");
            }
            if g(i) {
                ph.push("ː");
            }
            ph.push(v);
            coda = 0;
        } else if !last && (ph.is_empty() || coda > 0) {
            // opens a syllable
            ph.push(c);
            if g(i) {
                ph.push("ː");
            }
            ph.push("ɨ");
            coda = 0;
        } else if !last
            && ((i + 3 == n && fin)
                // a long consonant has a vowel on both sides: ይፈልጥ jɨfɐlːɨtʼ, ምውሳኽ mɨwɨsːax
                || g(i)
                || g(i + 1)
                // for, by + infinitive: ንምርዳእ nɨmɨrdaʔ, as ምርዳእ
                || (i == 1 && matches!(letters[0], 'ን' | 'ብ') && letters[1] == 'ም' && bare(2) && i + 3 < n && !bare(3))
                // a nasal closes the syllable before a stop: ጥቅምቲ tʼɨkʼɨmti, ምዝንጋዕ mɨzɨnɡaʕ
                || (i + 2 < n && bare(i + 1) && !bare(i + 2) && matches!(seg[i + 1].0, "n" | "m") && sonority(c) == 1 && (sonority(seg[i + 2].0) == 1 && seg[i + 2].0 != "ʔ" || seg[i + 2].0 == "j"))
                // two of the same: ምትእስሳር mɨtːɨʔɨssar
                || (i + 2 < n && bare(i + 1) && !bare(i + 2) && seg[i + 1].0 == seg[i + 2].0 && !g(i + 2))
                || (seg[i + 1].0 == "ɲ" && !seg[i + 1].1 && !seg[i + 1].2.is_empty())
                || (seg[i + 1].0 == "x" && !seg[i + 1].1)
                // a velar fricative (spirantised k) does not close a syllable before a bare guttural that opens one: ዝኽእል zɨxɨʔɨl, not zɨxʔɨl
                || (matches!(c, "x" | "xʷ" | "xʼ" | "xʼʷ") && ph.last() == Some(&"ɨ") && bare(i + 1) && matches!(seg[i + 1].0, "ʔ" | "ʕ" | "ħ" | "h") && i + 2 < n)
                || matches!((c, seg[i + 1].0), ("t", "ʃ") | ("d", "ʒ") | ("d", "z")))
        {
            // after a vowel, but it still opens a syllable: the final cluster comes first (ስምንት sɨmɨnt),
            // ɲ is long before a vowel (ማንኛው manɨɲaw) and x takes the vowel before it (ንስኻ nɨsɨxa), t + ʃ must not read as the affricate (ቤትሻ betɨʃa)
            ph.push(c);
            if g(i) {
                ph.push("ː");
            }
            ph.push("ɨ");
            coda = 0;
        } else if !last || coda == 0 {
            // coda after a vowel (a word that is one bare consonant stays bare)
            ph.push(c);
            coda = 1;
        } else if coda == 1 && fin {
            ph.push(c);
            coda = 2;
        } else {
            ph.push("ɨ");
            ph.push(c);
            coda = 1;
        }
    }
    ph.concat()
}

static ABBR: std::sync::OnceLock<Vec<(Vec<char>, String)>> = std::sync::OnceLock::new();

/// The punctuation pass before the shared tokenizer: Amharic's ([`am::marks`]) with Tigrinya's own abbreviations. Digits and the symbols
/// [`symbol`] names stay for the shared number code; other symbols are word boundaries. An unassigned code point
/// inside the Ethiopic blocks is dropped without splitting the word, as every other letter [`fidel`] does not read.
pub fn marks(text: &str) -> String {
    // Ethiopic numerals (፭, ፳፻፱) become the digits they stand for, read by [`cardinal`]
    let src: Vec<char> = crate::chars::vec(text);
    let mut num = String::with_capacity(text.len());
    let mut i = 0;
    while i < src.len() {
        let n = src[i..].iter().take_while(|&&c| matches!(c as u32, 0x1369..=0x137C)).count();
        if n > 0 {
            num.push_str(&am::numeral_value(&src[i..i + n]).to_string());
            i += n;
        } else {
            num.push(src[i]);
            i += 1;
        }
    }
    // dots that group thousands: two or more (1.250.000), or one before 000 (5.000); 3.141 stays a decimal
    let num = dot_thousands(&num);
    let kept: String = num.chars().filter(|&c| crate::chars::letter(c) || !matches!(c as u32, 0x1200..=0x135A | 0x1380..=0x138F | 0x2D80..=0x2DDF | 0xAB01..=0xAB2E)).collect();
    am::marks_abbr(&kept, ABBR.get_or_init(|| am::parse_abbr(include_str!("ti_abbr.tsv")))).chars().map(|c| if matches!(c, '₪' | '¥' | '₽' | '&' | '+' | '@' | '=') { ' ' } else { c }).collect()
}

/// `5.000` and `1.250.000` with the dots removed. The decimal point of Tigrinya text is the dot and its thousands separator the comma, so a single dot before
/// three digits is a decimal point (`3.141`, `1.609`) unless those digits are `000`; two or more dots before groups of three can only be thousands.
fn dot_thousands(t: &str) -> String {
    let cs: Vec<char> = crate::chars::vec(t);
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < cs.len() {
        if !cs[i].is_ascii_digit() || (i > 0 && (cs[i - 1].is_ascii_digit() || cs[i - 1] == '.' || cs[i - 1] == ',')) {
            out.push(cs[i]);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < cs.len() && (cs[j].is_ascii_digit() || (cs[j] == '.' && cs.get(j + 1).is_some_and(char::is_ascii_digit))) {
            j += 1;
        }
        let run: String = cs[i..j].iter().collect();
        let groups: Vec<&str> = run.split('.').collect();
        let grouped = (groups.len() > 2 || groups.get(1) == Some(&"000"))
            && (1..=3).contains(&groups[0].len())
            && !groups[0].starts_with('0')
            && groups[1..].iter().all(|g| g.len() == 3);
        if grouped {
            out.extend(groups);
        } else {
            out.push_str(&run);
        }
        i = j;
    }
    out
}

const UNITS: [&str; 10] = ["ዜሮ", "ሓደ", "ክልተ", "ሰለስተ", "ኣርባዕተ", "ሓሙሽተ", "ሽድሽተ", "ሸውዓተ", "ሸሞንተ", "ትሽዓተ"];
const TENS: [&str; 10] = ["", "ዓሰርተ", "ዕስራ", "ሰላሳ", "ኣርብዓ", "ሓምሳ", "ሱሳ", "ሰብዓ", "ሰማንያ", "ተስዓ"];
const SCALES: [&str; 4] = ["", "ሽሕ", "ሚልዮን", "ቢልዮን"];

/// A number word with the coordinating suffix `-ን` (*and*): `ሓደ` `ሓደን`; a final third-order syllable gives up
/// its vowel (`ሚእቲ` `ሚእትን`).
fn and(w: &str) -> String {
    let mut cs: Vec<char> = crate::chars::vec(w);
    if let Some(&l) = cs.last() {
        let u = l as u32;
        if (0x1200..=0x135A).contains(&u) && (u - 0x1200) % 8 == 2 {
            *cs.last_mut().unwrap() = char::from_u32(u + 3).unwrap_or(l);
        }
    }
    cs.into_iter().collect::<String>() + "ን"
}

/// 1..=99 as one conjunct list: `ዓሰርተ ሓደ` (11-19 one part), `ዕስራ` + `ሓደ` (21: two parts).
fn below_hundred(n: u128, parts: &mut Vec<Vec<String>>) {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match (t, u) {
        (0, 0) => {}
        (0, u) => parts.push(vec![UNITS[u].into()]),
        (1, 0) => parts.push(vec![TENS[1].into()]),
        (1, u) => parts.push(vec![TENS[1].into(), UNITS[u].into()]),
        (t, 0) => parts.push(vec![TENS[t].into()]),
        (t, u) => {
            parts.push(vec![TENS[t].into()]);
            parts.push(vec![UNITS[u].into()]);
        }
    }
}

/// 1..=999: hundreds (`ሚእቲ`, `ክልተ ሚእቲ`), then the rest.
fn below_thousand(n: u128, parts: &mut Vec<Vec<String>>) {
    let h = (n / 100) as usize;
    if h == 1 {
        parts.push(vec!["ሚእቲ".into()]);
    } else if h > 1 {
        parts.push(vec![UNITS[h].into(), "ሚእቲ".into()]);
    }
    below_hundred(n % 100, parts);
}

/// Number words. The parts of a compound number are joined with `-ን` on each of them, the Tigrinya
/// coordination (`ሱሳን ክልተን` 62, `ሽሕን ትሽዓተ ሚእትን ሰማንያን ሓደን` 1981); a number of one part has none
/// (`ዓሰርተ ሓሙሽተ` 15, `ክልተ ሽሕ` 2000). Past the billions the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec![UNITS[0].into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().bytes().map(|b| UNITS[(b - b'0') as usize].to_string()).collect();
    }
    let mut groups = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    let mut parts: Vec<Vec<String>> = Vec::new();
    for (k, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        if k == 0 {
            below_thousand(g, &mut parts);
        } else if g == 1 {
            parts.push(vec![SCALES[k].into()]);
        } else {
            // the multiplier and its scale are one part: ክልተ ሽሕ, ሱሳን ክልተን ሽሕ
            let mut sub = Vec::new();
            below_thousand(g, &mut sub);
            let many = sub.len() > 1;
            let mut p: Vec<String> = Vec::new();
            for mut q in sub {
                if many
                    && let Some(l) = q.last_mut() {
                        *l = and(l);
                    }
                p.extend(q);
            }
            p.push(SCALES[k].into());
            parts.push(p);
        }
    }
    if parts.len() == 1 {
        return parts.pop().unwrap_or_default();
    }
    let mut out = Vec::new();
    for mut p in parts {
        if let Some(l) = p.last_mut() {
            *l = and(l);
        }
        out.extend(p);
    }
    out
}

/// Words for a spoken symbol after or before a number.
pub fn symbol(c: char) -> Option<&'static str> {
    match c {
        '%' => Some("ሚእታዊ"),
        '$' => Some("ዶላር"),
        '€' => Some("ዩሮ"),
        '£' => Some("ፓውንድ"),
        '°' => Some("ዲግሪ"),
        _ => None,
    }
}

/// Sentence pass: Amharic's (a mark never stands alone).
pub fn join(outs: &mut Vec<Out>) {
    am::join(outs);
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_consonants_of_grammatical_words() {
        for (w, p) in [("ኣለዎ", "ʔalːɐwːo"), ("ኣሎኒ", "ʔalːonːi"), ("የብሉን", "jɐbɨlːun"), ("ዘሎ", "zɐlːo"), ("የለን", "jɐlːɐn"), ("እዩ", "ʔɨjːu"), ("ንሱ", "nɨsːu"), ("ኩሎም", "kulːom"), ("ምልክት", "mɨlɨkːɨt"), ("እቲ", "ʔɨti"), ("ከልቢ", "kɐlbi"), ("ሰላም", "sɐlam")] {
            assert_eq!(super::word(w), p, "{w}");
        }
    }

    // HornMorpho only: begin
    #[test]
    fn long_consonants_from_hornmorpho() {
        for (w, p) in [("ዝርርብ", "zɨrɨrːɨb"), ("ምትሕግጋዝ", "mɨtːɨħɨɡɡaz"), ("ደቁ", "dɐkʼːu"), ("ዓድና", "ʕadːɨna"), ("እናበለ", "ʔɨnːabɐlɐ"), ("ሕዳር", "ħɨdːar")] {
            assert_eq!(super::word(w), p, "{w}");
        }
    }
    // HornMorpho only: end

    #[test]
    fn long_consonants_of_nouns_and_endings() {
        for (w, p) in [
            ("ሓርነት", "ħarɨnːɐt"), ("ዓይነት", "ʕajnɐt"), ("ሓደገኛ", "ħadɐɡɐɲːa"), ("ገዛውቲ", "ɡɐzawɨtːi"), ("ጸሊም", "sʼɐlːim"), ("ጸላም", "sʼɐlːam"), ("ጸለምቲ", "sʼɐlːɐmti"), ("ሰላም", "sɐlam"),
            ("ምፍላጥ", "mɨflatʼ"), ("ንምፍላጥ", "nɨmɨflatʼ"), ("ልቦም", "lɨbːom"), ("በለትኒ", "bɐlɐtɨnːi"), ("ነይሩኒ", "nɐjrunːi"), ("ይሰቲ", "jɨsɐtːi"), ("ይመውት", "jɨmɐwːɨt"), ("ውሱን", "wɨsːun"), ("ክፉት", "kɨfut"),
        ] {
            assert_eq!(super::word(w), p, "{w}");
        }
    }
}
