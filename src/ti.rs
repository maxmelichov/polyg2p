//! Tigrinya grapheme-to-phoneme: Ge'ez script (fidel) to IPA. Rules only.
//!
//! The script, the punctuation pass and the sentence pass are Amharic's ([`crate::am`]); what differs is
//! the reading of a few rows and the first order:
//!
//! * `ሐ` is `ħ`, `ዐ` is `ʕ` (a consonant here, not a vowel carrier), `ኸ ዀ` are `x xʷ`, `ቐ ቘ` are `xʼ xʼʷ`
//!   (`ʷ` before `ʼ`, the order the trained Amharic `kʼʷ` has); `ኀ` stays `h`. The letter table agrees with
//!   HornMorpho's `ti_conv_ipa.txt` (Gasser), see `docs/results/ti.md`.
//! * The first order is `ɐ`, and no guttural takes `a` there: `አ` `ʔɐ`, `ኣ` `ʔa`, `ሐ` `ħɐ`, `ዐ` `ʕɐ`.
//! * A word does not start with a vowel: the glottal stop is written word-initially too, and a final bare
//!   `እ` after a vowel is `ʔ` only.
//! * The sixth-order `ɨ` is placed by the syllabification of `am.rs`, with the Tigrinya suffix set: only `-ን`
//!   and `-ም` (`n m`) never close a final cluster, and a guttural (`h ħ ʕ ʔ`) opens none. The Amharic
//!   cluster word list and the perfective endings do not apply and are not carried over.
//! * `STEMS` keeps three stems whose `ɨ` stands next to a long consonant the script does not write.
//!
//! Gemination is not written in fidel. It is predicted for the forms of listed verb roots only ([`crate::eth_verbs`]);
//! in nouns it is missing. `POLYG2P_TI_GEM=0` switches it off. Spirantisation of `k`/`q` after a vowel is not written either and not predicted. ASCII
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

/// Stems read as listed when one of the letters in `.1` follows: (letters, next letter, phonemes, also after
/// a proclitic). `ክልተ` *two* (Wiktionary `kɨlɨtːɐ`), `ሽድሽተ` *six* (`ʃɨdːɨʃtɐ`), `ኤርትራ` Eritrea (`ʔerɨtra`).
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
/// `n m ʃ x` do not close one (the suffixes `-ን -ም -ሽ -ኽ`), and neither do the other consonants the Wiktionary
/// pronunciations and romanizations write with `ɨ` before them at the end of a word (`ሓርሽ ħarɨʃ`, `ድንች dɨnɨtʃ`,
/// `መፍትሕ mɐftɨħ`, `ብርጭቕ bɨrtʃʼɨxʼ`, `በግዕ bɐɡɨʕ`, `ቅንፍዝ kʼɨnɨfz`, `ብርግጽ bɨrɡɨsʼ`): `ʃ tʃ ħ ʕ ʔ xʼ sʼ z`.
fn coda_ok(c1: &str, c2: &str) -> bool {
    if matches!(c2, "n" | "m" | "x" | "ʃ" | "tʃ" | "ħ" | "ʕ" | "ʔ" | "xʼ" | "sʼ" | "z") || c1 == c2 || matches!(c1, "h" | "ħ" | "ʕ" | "ʔ") {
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

/// The long letter of a grammatical word or an everyday noun. There is, have (ኣሎ, ኣለዎ ʔalːɐwo, ዘለዉ, የለን jɐlːɐn), the copula (እዩ ʔɨjːu), he, she, they (ንሱ nɨsːu), all (ኩሎም kulːom) and the nouns below, bare or after a proclitic.
fn closed_class(l: &[char]) -> Option<usize> {
    const WORDS: &[(&str, usize)] = &[
        ("እዩ", 1), ("እያ", 1), ("እዮም", 1), ("እየን", 1), ("እየ", 1),
        ("ንሱ", 1), ("ንሳ", 1), ("ንሶም", 1), ("ንሰን", 1), ("ኩሉ", 1), ("ኩላ", 1), ("ኩሎም", 1), ("ኩለን", 1), ("ኩሉም", 1), ("ሕዚ", 1), ("ሓቂ", 1), ("ደቂ", 1), ("ወዲ", 1), ("ዓዲ", 1), ("ልቢ", 1), ("ሕጊ", 1),
        ("ሕጋዊ", 1), ("ክሲ", 1), ("ደገ", 1), ("መገዲ", 2), ("ጉዳይ", 1), ("ክልል", 1), ("ውሱን", 1), ("ውድድር", 2), ("ፍልልይ", 2), ("ምልክት", 2), ("ምልክታት", 2),
    ];
    let is = |w: &str, l: &[char]| w.chars().eq(l.iter().copied());
    if l.len() >= 2 && matches!(l[0], 'ኣ' | 'ዘ' | 'ከ' | 'የ') && (matches!(l[1], 'ሎ' | 'ላ') && l.len() <= 3 || l[1] == 'ለ' && l.len() >= 3) {
        let rest: String = l[2..].iter().collect();
        if matches!(rest.as_str(), "" | "ን" | "ው" | "ዉ" | "ዋ" | "ዎ" | "ዎም" | "ወን" | "ኒ" | "ና" | "ካ" | "ኪ" | "ኩም" | "ክን" | "ኹ" | "ኻ" | "ኺ" | "ኹም" | "ኽን" | "ዎን" | "ዋን" | "ዉን" | "ምን") {
            return Some(1);
        }
    }
    let bare = WORDS.iter().find(|(w, _)| is(w, l)).map(|&(_, at)| at);
    let after = || WORDS.iter().find(|(w, _)| l.len() > 2 && is(w, &l[1..])).map(|&(_, at)| at + 1);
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
    if let Some(at) = closed_class(letters) {
        return (0..letters.len()).map(|i| i == at).collect();
    }
    let mut m = crate::eth_verbs::EthVerbs::tigrinya().marks(letters).unwrap_or_default();
    for (x, s) in m.iter_mut().zip(seg) {
        *x &= !s.1 && !matches!(s.0, "h" | "ħ" | "ʔ" | "ʕ");
    }
    if let Some(x) = m.first_mut() {
        *x = false;
    }
    m
}

/// Context-free phonemes of one word: its fidel letters as one run (anything else in the token is skipped).
pub fn word(lw: &str) -> String {
    let letters: Vec<char> = lw.chars().filter(|&c| fidel(c).is_some()).collect();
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
                || (seg[i + 1].0 == "ɲ" && !seg[i + 1].1 && !seg[i + 1].2.is_empty())
                || (seg[i + 1].0 == "x" && !seg[i + 1].1)
                // a velar fricative (spirantised k) does not close a syllable before a bare guttural that opens one:
                // ዝኽእል zɨxɨʔɨl, not zɨxʔɨl (see docs/results/ti.md)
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
    let src: Vec<char> = text.chars().collect();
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
    let kept: String = num.chars().filter(|&c| c.is_alphabetic() || !matches!(c as u32, 0x1200..=0x135A | 0x1380..=0x138F | 0x2D80..=0x2DDF | 0xAB01..=0xAB2E)).collect();
    am::marks_abbr(&kept, ABBR.get_or_init(|| am::parse_abbr(include_str!("ti_abbr.tsv")))).chars().map(|c| if matches!(c, '₪' | '¥' | '₽' | '&' | '+' | '@' | '=') { ' ' } else { c }).collect()
}

/// `5.000` and `1.250.000` with the dots removed. The decimal point of Tigrinya text is the dot and its
/// thousands separator the comma (CLDR `ti`), so a single dot before three digits is a decimal point (`3.141`,
/// `1.609`) unless those digits are `000`; two or more dots before groups of three can only be thousands.
fn dot_thousands(t: &str) -> String {
    let cs: Vec<char> = t.chars().collect();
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
    let mut cs: Vec<char> = w.chars().collect();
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
                if many {
                    if let Some(l) = q.last_mut() {
                        *l = and(l);
                    }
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
        for (w, p) in [("ኣለዎ", "ʔalːɐwo"), ("ዘሎ", "zɐlːo"), ("የለን", "jɐlːɐn"), ("እዩ", "ʔɨjːu"), ("ንሱ", "nɨsːu"), ("ኩሎም", "kulːom"), ("ምልክት", "mɨlɨkːɨt"), ("እቲ", "ʔɨti"), ("ከልቢ", "kɐlbi"), ("ሰላም", "sɐlam")] {
            assert_eq!(super::word(w), p, "{w}");
        }
    }
}
