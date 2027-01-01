//! Bengali grapheme-to-phoneme rules in espeak-ng notation, rules only.
//!
//! Built on the Brahmic decoder (`indic.rs`). The Bengali rules:
//! * the inherent vowel is `ɔ`; it is raised to `o` when the next vowel is `i` or `u` (right to left, so a
//!   raised vowel does not raise its neighbour: the gold shows no chain and no raising in the last syllable);
//!   the second vowel of a two-syllable `CɔCɔC` word is `o` (`গরম ɡɔɾom`, `খবর kʰɔbor`), not after an initial `অ`;
//! * a final inherent vowel is dropped after a single consonant, and kept (as `o`) after a conjunct, in
//!   `-ীয় -িত` and in a few frequent words; the inherent vowel of the second syllable goes in VC_CV
//!   (`করতে korte`), but a word-initial `অ` does not open that frame;
//! * `য়` is a glide (also before a consonant: `হয়তো hɔjto`); `ড় ঢ়` are `ɽ ɽʱ`; a ba-phala after a consonant is
//!   not read and doubles it (`বিশ্ব biʃʃo`, `স্বাধীন ʃadʰin`), except after `ম ব হ র` and in `উদ্ব`; an inherent
//!   vowel before a final `ও` is silent (`আরও aɾo`); `ক্ষ` is `kkʰ`, `জ্ঞ` is `ɡɡ`; `C্য` doubles the consonant and an
//!   `া` after it is `æ` (`ব্যাকরণ bæk..`); `শ ষ` are `ʃ`; `স` is `ʃ`, but `s` before a dental / labial in a conjunct;
//! * `ং` is `ŋ`, `ঁ` nasalises the vowel; stress on the first syllable (espeak writes secondary stress too;
//!   it is not written here).

use std::sync::OnceLock;

use crate::indic::{self, U};
use crate::lettag::{self, LetTag};
use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "দশমিক";
/// English letter names as spoken in bn text (ए बी सी style), phonemized by this module's own rules.
pub const LETTERS: Option<&[&str; 26]> = Some(&["ˈe", "bˈi", "ʃˈi", "ɖˈi", "ˈi", "ˈef", "ɟˈi", "ˈejʧ", "ˈaj", "ɟˈe", "kˈe", "ˈel", "ˈem", "ˈen", "ˈo", "pˈi", "kˈiu", "ˈaɾ", "ˈeʃ", "ʈˈi", "ˈiu", "bʰˈi", "ɖˈabliu", "ˈekʃo", "wˈaj", "ɟˈeɖ"]);

/// Verbs whose finite present (সে করে kɔɾe) and perfective participle (করে koɾe "having done") share one spelling: the
/// participle has the raised vowel (Google's bn/data/verbs.tsv documents the pair).
const FINITE_OR_PARTICIPLE: [&str; 13] = ["করে", "বলে", "ধরে", "চলে", "পড়ে", "মরে", "সরে", "নড়ে", "ঝরে", "গলে", "ভরে", "লড়ে", "বসে"];

/// Bengali is verb-final: a form of [`FINITE_OR_PARTICIPLE`] is finite at the end of a clause or before a negation or
/// question particle, else the participle (কাজ করে বাড়ি যায় koɾe; কাজ করে। kɔɾe). A word on its own is the finite form.
pub fn join(outs: &mut [Out]) {
    for i in 0..outs.len() {
        // (ড় is one character or two)
        let same = |v: &str| {
            let one = |s: &str| if s.contains("ড\u{09BC}") { s.replace("ড\u{09BC}", "\u{09DC}") } else { s.to_string() };
            v.chars().next() == outs[i].src.chars().next() && one(v) == one(&outs[i].src)
        };
        if !outs[i].src.ends_with('ে') || !FINITE_OR_PARTICIPLE.iter().any(|v| same(v)) {
            continue;
        }
        let finite = outs[i].pause_after || !outs[i].punct.is_empty() || outs.get(i + 1).is_none_or(|n| matches!(n.src.as_str(), "না" | "নাকি" | "কি" | "তো" | "কেন"));
        let (from, to) = if finite { ('o', "ɔ") } else { ('ɔ', "o") };
        outs[i].ph = outs[i].ph.replacen(from, to, 1);
    }
}

const NUM: indic::Indian = indic::Indian {
    ones: "শূন্য এক দুই তিন চার পাঁচ ছয় সাত আট নয় \
           দশ এগারো বারো তেরো চৌদ্দ পনেরো ষোলো সতেরো আঠারো ঊনিশ \
           বিশ একুশ বাইশ তেইশ চব্বিশ পঁচিশ ছাব্বিশ সাতাশ আটাশ ঊনত্রিশ \
           ত্রিশ একত্রিশ বত্রিশ তেত্রিশ চৌত্রিশ পঁয়ত্রিশ ছত্রিশ সাঁইত্রিশ আটত্রিশ ঊনচল্লিশ \
           চল্লিশ একচল্লিশ বিয়াল্লিশ তেতাল্লিশ চুয়াল্লিশ পঁয়তাল্লিশ ছেচল্লিশ সাতচল্লিশ আটচল্লিশ ঊনপঞ্চাশ \
           পঞ্চাশ একান্ন বাহান্ন তিপ্পান্ন চুয়ান্ন পঞ্চান্ন ছাপ্পান্ন সাতান্ন আটান্ন ঊনষাট \
           ষাট একষট্টি বাষট্টি তেষট্টি চৌষট্টি পঁয়ষট্টি ছেষট্টি সাতষট্টি আটষট্টি ঊনসত্তর \
           সত্তর একাত্তর বাহাত্তর তিয়াত্তর চুয়াত্তর পঁচাত্তর ছিয়াত্তর সাতাত্তর আটাত্তর ঊনআশি \
           আশি একাশি বিরাশি তিরাশি চুরাশি পঁচাশি ছিয়াশি সাতাশি অষ্টাশি ঊননব্বই \
           নব্বই একানব্বই বিরানব্বই তিরানব্বই চুরানব্বই পঁচানব্বই ছিয়ানব্বই সাতানব্বই আটানব্বই নিরানব্বই",
    hundred: "এক_শো দুই_শো তিন_শো চার_শো পাঁচ_শো ছয়_শো সাত_শো আট_শো নয়_শো",
    hundred_rem: "এক_শো দুই_শো তিন_শো চার_শো পাঁচ_শো ছয়_শো সাত_শো আট_শো নয়_শো",
    scales: ["হাজার", "লাখ", "কোটি", "", ""], // 10^9 up: see `cardinal`
    max: 1_000_000_000,
};

/// Cardinals in the Indian system. `কোটি` is the largest scale word in use: 10^9 is এক শো কোটি, and any number of crores is
/// read before it (117 055 051 760 = এগারো হাজার সাত শো পাঁচ কোটি ...). From 10^14 up the digits are read one by one.
pub fn cardinal(n: u128) -> Vec<String> {
    const CRORE: u128 = 10_000_000;
    if (100 * CRORE..CRORE * CRORE).contains(&n) {
        let mut out = NUM.cardinal(n / CRORE);
        out.push("কোটি".into());
        if n % CRORE > 0 {
            out.extend(NUM.cardinal(n % CRORE));
        }
        return out;
    }
    NUM.cardinal(n)
}

/// Spoken symbols (% $ € £ & + @ ° =); the amount comes first, the unit word after it.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "শতাংশ",
        '$' => "ডলার",
        '€' => "ইউরো",
        '£' => "পাউন্ড",
        '&' => "এবং",
        '+' => "প্লাস",
        '@' => "অ্যাট",
        '°' => "ডিগ্রি",
        '=' => "সমান",
        '¥' => "ইয়েন",
        '₹' => "রুপি",
        _ => return None,
    })
}

fn cons(off: u32, nukta: bool) -> &'static str {
    if nukta {
        match off {
            0x21 => return "ɽ",
            0x22 => return "ɽʰ",
            0x2F => return "j",
            _ => {}
        }
    }
    match off {
        0x15 => "k", 0x16 => "kʰ", 0x17 => "ɡ", 0x18 => "ɡʰ", 0x19 => "ŋ",
        0x1A => "tʃ", 0x1B => "tʃʰ", 0x1C => "ɟ", 0x1D => "ɟʰ", 0x1E => "n",
        0x1F => "ʈ", 0x20 => "ʈʰ", 0x21 => "ɖ", 0x22 => "ɖʰ", 0x23 => "n",
        0x24 => "t", 0x25 => "tʰ", 0x26 => "d", 0x27 => "dʰ", 0x28 => "n",
        0x2A => "p", 0x2B => "f", 0x2C => "b", 0x2D => "bʰ", 0x2E => "m",
        0x2F => "ɟ", 0x30 | 0x31 => "ɾ", 0x32 => "l", 0x36 | 0x37 | 0x38 => "ʃ", 0x39 => "h",
        _ => "",
    }
}

/// Vowel quality of an independent vowel / sign: "ɔ" marks the inherent-like `অ`.
fn vowel(v: u32) -> &'static str {
    match indic::vowel_letter(v) {
        0x05 => "ɔ", 0x06 => "a", 0x07 | 0x08 => "i", 0x09 | 0x0A => "u", 0x0B | 0x60 => "ɾi",
        0x0F | 0x0E | 0x46 | 0x47 => "e", 0x10 | 0x48 => "oi", 0x13 | 0x12 | 0x4A | 0x4B => "o", 0x14 => "ou",
        _ => "",
    }
}

struct Seg {
    ph: String,
    vowel: bool,
    inh: bool,
}

fn c(ph: &str) -> Seg {
    Seg { ph: ph.to_string(), vowel: false, inh: false }
}

/// Letter tagger trained on Google's Bengali pronunciation dictionary (CC BY 4.0, see NOTICE; tools/google_lex.py).
fn tagger() -> &'static LetTag {
    static T: OnceLock<LetTag> = OnceLock::new();
    T.get_or_init(|| LetTag::from_static(include_bytes!("../data/bn.ltag")))
}

/// The spelling the tagger sees (`fold` in tools/google_lex.py): letter + nukta as one character, joiners dropped but
/// for the ZWJ of `র‍্য`, chandrabindu taken out. The second value marks the letters a chandrabindu followed.
fn letters(w: &str) -> (Vec<char>, Vec<bool>) {
    let (mut out, mut nasal): (Vec<char>, Vec<bool>) = (Vec::new(), Vec::new());
    let cs: Vec<char> = crate::chars::vec(&w);
    let mut i = 0;
    while i < cs.len() {
        let c = match cs[i] {
            'র' if cs[i + 1..].starts_with(&['\u{200D}', '্', 'য']) => {
                out.extend(['র', '\u{200D}']);
                nasal.extend([false, false]);
                i += 3;
                continue;
            }
            '\u{200C}' | '\u{200D}' | '-' | '‐' | '\'' | '·' => {
                i += 1;
                continue;
            }
            'ঁ' => {
                if let Some(n) = nasal.last_mut() {
                    *n = true;
                }
                i += 1;
                continue;
            }
            '\u{09BC}' => {
                if let Some(l) = out.last_mut() {
                    *l = match *l {
                        'য' => '\u{09DF}',
                        'ড' => '\u{09DC}',
                        'ঢ' => '\u{09DD}',
                        x => x,
                    };
                }
                i += 1;
                continue;
            }
            c => c,
        };
        out.push(c);
        nasal.push(false);
        i += 1;
    }
    (out, nasal)
}

/// Native stems whose স is ʃ. The source writes s in some of their most frequent words (সময়, সে, সদস্য, সমস্যা) and ʃ in
/// nearly all their relatives (সম-: 362 of 379; সরকারী but সরকার, সরকারি), as Wiktionary does everywhere; s stays in loans (সিস্টেম, সালফার).
/// The first two rows: native words the tagger reads with s in one form and ʃ in the others (সাংবাদিক, সপ্তাহে, সোনা, সৌন্দর্য; শোউন্‌দোর্‌জো in the
/// school list of docs/results/bn.md).
const NATIVE_S: [&str; 45] = [
    "সপ্ত", "সাংব", "সারাদ", "সোনা", "সুনাম", "সৌন্দ", "সৌজন্য", "সৌম্য", "সাম্প্র", "সন্ন", "সহ্য", "সহবাস", "সাশ্র", "সৈনিক", "সুবর্ণ", "সুপারিশ", "সাভার", "সাজা",
    "সার্থক", "সেহেতু", "সি\u{09DC}ি", "সি\u{09DC}ী", "সুব্রত", "সুলভ", "সুদূর", "সাতান",
    "সম", "সরকার", "সং", "সন্ধ", "সন্ত", "সন্দ", "সত", "সব", "সর্ব", "সকাল", "সকল", "সদর", "সদস্য", "সঙ্গ", "সাধ", "সাথ", "সুন্দ", "সূর্য", "সেখান",
];

/// The same inside a word, after another word or a prefix (একসাথে, এসময়, অসংখ্য, আত্মসমর্পণ, মানবসম্পদ); not মিসকল.
const NATIVE_S_INSIDE: [&str; 9] = ["সম\u{09DF}", "সমর্প", "সংখ্য", "সাথে", "সকল", "সহা\u{09DF}", "সন্ত", "সম্ম", "সম্প"];

/// Frequent words the source reads against the standard pronunciation, or by the rarer of two readings (হলে "if it is",
/// not "in the hall").
fn frequent(w: &str) -> Option<&'static str> {
    Some(match w {
        "এমন" => "æmon",
        "প্রা\u{09DF}শ" => "pɾajʃo",
        "কেন" => "kæno",
        "হলে" => "hole",
        "হল" => "holo", // হলো "became", far more frequent than the hall
        "মত" => "mɔto", // মতো
        "হতো" => "hoto",
        "হ\u{09DF}তো" => "hɔjto",
        "হ\u{09DF}নি" => "hɔjni",
        "এটাই" => "eʈaj",
        "এবারই" => "ebaɾi",
        "সরকারী" => "ʃɔɾkaɾi",
        "যেসব" => "ɟeʃɔb",
        "সরাসরি" => "ʃɔɾaʃoɾi",
        "আও\u{09DF}ামী" => "awami",
        "যাও\u{09DF}ার" => "ɟawaɾ",
        "সঙ্গে" => "ʃɔŋɡe",
        "দলের" => "dɔleɾ",
        "হন" => "hɔn",
        "একই" => "ækoj",
        "নিশ্চিত" => "niʃtʃito",
        "ব্যতীত" => "betito", // NCTB grammar: ব্যতীত [বেতিতো]
        _ => return None,
    })
}

/// Nouns the source reads against the standard pronunciation; [`ENDINGS`] may follow.
const NOUNS: [(&str, &str); 42] = [
    ("হও\u{09DF}া", "hɔwa"), ("এলাকা", "elaka"), ("কেবল", "kebol"), ("ব\u{09DF}স", "bɔjoʃ"), ("আগস্ট", "aɡosʈ"), ("কাপ\u{09DC}", "kapoɽ"), ("বেগম", "beɡom"),
    ("অর্জন", "ɔɾɟon"), ("আ\u{09DF}োজন", "ajoɟon"), ("অপরাধ", "ɔpoɾadʰ"), ("উত্তর", "uttoɾ"), ("শিক্ষক", "ʃikkʰok"), ("অধ্যাপক", "oddʰapok"), ("কৃষক", "kɾiʃok"),
    ("যুবক", "ɟubok"), ("প্রশিক্ষণ", "pɾoʃikkʰon"), ("সংরক্ষণ", "ʃɔŋɾokkʰon"), ("উন্ন\u{09DF}ন", "unnɔjon"), ("মন্তব্য", "montobbo"), ("বৈঠক", "bojʈʰok"),
    ("ডলার", "ɖɔlaɾ"), ("আপন", "apon"), ("আচরণ", "aʧoɾon"), ("দুজন", "duɟon"), ("তিনজন", "tinɟon"), ("চারজন", "ʧaɾɟon"), ("কৌশল", "kouʃol"), ("দর্শন", "dɔɾʃon"),
    ("প্রদর্শন", "pɾodɔɾʃon"), ("আগমন", "aɡomon"), ("বন্ধন", "bɔndʰon"), ("বিবরণ", "bibɔɾon"), ("ধরন", "dʰɔɾon"), ("বেলা", "bæla"), ("মেলা", "mæla"), ("লেখা", "lekʰa"),
    ("সমর্থক", "ʃɔmoɾtʰok"), ("বন্দর", "bɔndoɾ"), ("সম্পর্ক", "ʃɔmpɔɾko"), ("বিতর্ক", "bitɔɾko"), ("বঙ্গবন্ধু", "boŋɡobondʰu"), ("বিপর্য\u{09DF}", "bipoɾɟɔj"),
];

/// Case endings. The source changes ɔ and o at random between a word and its forms (নির্বাচন -tʃon,
/// নির্বাচনের -tʃɔneɾ: one inflected word in ten), so `word` reads the noun as well.
const ENDINGS: [(&str, &str); 8] = [("দের", "deɾ"), ("ের", "eɾ"), ("কে", "ke"), ("টি", "ʈi"), ("টা", "ʈa"), ("রা", "ɾa"), ("ে", "e"), ("র", "ɾ")];

/// The noun of three letters or more and its ending.
fn noun(w: &str) -> Option<(&str, &'static str, &'static str)> {
    let fits = |s: &str, e: &str| s.chars().count() > 2 && !s.ends_with('্') && (e != "র" || !s.ends_with(is_cons));
    ENDINGS.iter().find_map(|(e, ph)| w.strip_suffix(e).filter(|s| fits(s, e)).map(|s| (s, *e, *ph)))
}

/// Forms of verbs in -এ- that have æ: present tense, and গেছ- গেল- (দেয় দ্যায়্, দেন দ্যান্, গেছে গ্যাছে, গেল and গেলো গ্যালো, গেলেন গ্যালেন্, দেখো দ্যাখো, ফেলেন ফ্যালেন্; খেলা খ্যালা).
/// bn.wikipedia.org, বাংলা ধ্বনিতত্ত্ব, section on vowel change. খেলেন, খেলো, দেখে, ফেলে are also forms with e and are left as they are.
const OPEN_E: [&str; 14] = ["দে\u{09DF}", "নে\u{09DF}", "দেন", "নেন", "গেছ", "গেছে", "গেছেন", "গেলো", "গেলেন", "ফেলেন", "বেচেন", "খেলা", "খেলার", "খেলা\u{09DF}"];

fn native_s(w: &str) -> bool {
    matches!(w, "সে" | "সেই" | "সাত") || (NATIVE_S.iter().any(|p| w.starts_with(p)) && !w.starts_with("সমার"))
}

/// Loans whose first vowel stays ɔ before the letters that raise it in Bengali words (হল্যান্ড, কম্যান্ডার, ফর্মুলা).
const LOANS: [&str; 12] = ["র\u{09DF}্য", "হল্য", "কম্য", "স্ক\u{09DF}্য", "কম্প্য", "মর্গ্য", "টম্য", "কম্ব্য", "ফর্ম", "ডকু", "পপু", "কম্পু"];

/// Stems whose first অ is o: before i of the next syllable (rule 1 of the source; loans like কমিটি keep ɔ, so the stems are named),
/// the ra-phala words of rule 8, and the words it lists apart (মন্দ মন্ত্র নখ মঙ্গল ব্রহ্ম, মন্বন্তর ধন্বন্তরি অন্বেষণ).
const RAISED: [&str; 38] = [
    "সরু", "জঙ্গি", "জঙ্গী", "জয়ী", "কতিপ", "ফণী", "ফড়ি", "ছড়ি", "চড়ি", "গড়ি", "রঙ্গি", "রঙ্গী", "রক্তি", "ধর্মী", "কনিষ্ঠ", "বঙ্গী", "স্থলী",
    "ক্রম", "শ্রম", "শ্রব", "ভ্রম", "ভ্রষ্ট", "ব্রত", "ব্রজ", "গ্রহ", "ত্রস্ত", "মন্দ", "মন্ত্র", "নখ", "মঙ্গল", "ব্রহ্ম", "মন্ব", "ধন্ব", "অন্বেষ",
    "অক্ষর", "অক্ষি", "অগ্নি", "অধ্য",
];

fn is_cons(c: char) -> bool {
    matches!(c, 'ক'..='হ' | '\u{09DC}' | '\u{09DD}' | '\u{09DF}' | 'ৎ')
}

/// The first অ of a word is o before ু ূ ৃ of the next syllable, before a ya-phala, ক্ষ and জ্ঞ, and in some words of their own; a
/// negative অ- and the prefix স- keep ɔ. R. Tagore, "বাংলা উচ্চারণ" (rabindra-rachanabali.nltr.org/print/6712 and 6690); the school
/// grammar of Bangladesh has the same rules (পক্ষ পোক্‌খো, বন্যা বোন্‌না, মর্যাদা মোর্‌জাদা).
fn raised(w: &str, l: &[char]) -> bool {
    if RAISED.iter().any(|p| w.starts_with(p)) || w == "অক্ষ" {
        return true;
    }
    // two letters before ন ণ (rule 6), with their endings
    let stem = ["ের", "কে", "টা", "টি", "ে"].iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w);
    if ["বন", "ধন", "জন", "মন", "পণ", "ক্ষণ"].contains(&stem) {
        return true;
    }
    if l[0] == 'অ' {
        return ["অদ্য", "অত্য", "অন্য", "অভ্য"].iter().any(|p| w.starts_with(p));
    }
    if !is_cons(l[0]) || LOANS.iter().any(|p| w.starts_with(p)) {
        return false;
    }
    let cluster = |mut i: usize| {
        while l.get(i + 1) == Some(&'্') && l.get(i + 2).is_some_and(|c| is_cons(*c)) {
            i += 2;
        }
        i
    };
    let a = cluster(0) + 1; // the first letter of the second syllable
    if !l.get(a).is_some_and(|c| is_cons(*c)) {
        return false;
    }
    let b = cluster(a);
    if b > a && l[b] == 'য' {
        return true;
    }
    let ksha = l[a..].starts_with(&['ক', '্', 'ষ']) || l[a..].starts_with(&['জ', '্', 'ঞ']);
    let sign = matches!(l.get(b + 1), Some('ু' | 'ূ' | 'ৃ')) || l[b + 1..].starts_with(&['ি', '\u{09DF}', 'ে']);
    l[0] != 'স' && (ksha || sign)
}

/// The conjuncts the tagger misreads (its dictionary has few of them), as the school grammar reads them: হ্ম হ্ন হ্ণ হ্ল have the h last (ব্রাহ্মণ
/// ব্রাম্‌হোন্, চিহ্ন চিন্‌হো, আহ্লাদ আল্‌হাদ), হ্ব is a vowel and bʰ (আহ্বান আওভান্, জিহ্বা জিউ্ভা), ক্ব দ্ম and দ্ব of বিদ্বান are doubled (পক্ব পক্‌কো,
/// পদ্ম পদ্‌দো), জ্ঞান has æ (বিজ্ঞান বিগ্‌গ্যান্), শ্র শ্ল have s (শ্রমিক স্রোমিক), an অ before র্য is o (সৌন্দর্য শোউন্‌দোর্‌জো), and ঃ doubles the next consonant
/// (অতঃপর অতোপ্‌পর্). Sources in docs/results/bn.md.
fn conjuncts(w: &str, l: &[char], ph: &mut [String]) {
    let n = l.len();
    let vow = |s: &str| s.char_indices().find(|(_, c)| lettag::is_vowel(*c)).map_or(String::new(), |(k, _)| s[k..].to_string());
    // the vowel after a conjunct whose last letter is k: what the tagger read, and never nothing unless a sign follows
    let after = |ph: &[String], k: usize| {
        let v = vow(&ph[k]);
        let sign = l.get(k + 1).is_some_and(|c| !is_cons(*c));
        if v.is_empty() && !sign { "o".to_string() } else { v }
    };
    for i in 0..n {
        if l[i] == 'ঃ' && i > 0 && l.get(i + 1).is_some_and(|c| is_cons(*c)) && l.get(i + 2) != Some(&'্') {
            let next = ph[i + 1].clone();
            let c: String = next.chars().take_while(|c| !lettag::is_vowel(*c)).collect();
            let first = c.chars().next();
            let doubled = c.chars().filter(|x| Some(*x) == first).count() > 1 || ph[i].chars().last().is_some_and(|x| !lettag::is_vowel(x));
            if !doubled {
                ph[i].extend(first);
            }
            if i + 2 == n {
                ph[i + 1] = c + &after(ph, i + 1); // দুঃখ
            }
        }
        if i + 2 >= n || l[i + 1] != '্' {
            continue;
        }
        let v = after(ph, i + 2);
        let free = i > 0 && l[i - 1] != '্';
        let pair = match (l[i], l[i + 2]) {
            ('হ', 'ম') if i > 0 => ("m", "h"),
            ('হ', 'ন' | 'ণ') if i > 0 => ("n", "h"),
            ('হ', 'ল') if i > 0 => ("l", "h"),
            ('হ', 'ব') if i > 0 => (if l[i - 1] == 'ি' { "u" } else { "o" }, "bʰ"),
            ('ক', 'ব') if free => ("k", "k"),
            ('দ', 'ম') if free => ("d", "d"),
            ('দ', 'ব') if w.starts_with("বিদ্ব") && i == 2 || w.starts_with("অদ্বি") || w.starts_with("অদ্বৈ") => ("d", "d"),
            // নিজস্ব, রাজস্ব: the letter before keeps its vowel and the conjunct is doubled (not in compounds, উদাহরণস্বরূপ)
            ('স', 'ব') if free && is_cons(l[i - 1]) && vow(&ph[i - 1]).is_empty() && matches!(l[i + 3..], [] | ['ে'] | ['ে', 'র'] | ['ক', 'ে'] | ['ত', 'া'] | ['ল', ..]) => {
                ph[i - 1].push('o');
                ("ʃ", "ʃ")
            }
            _ => ("", ""),
        };
        if !pair.0.is_empty() {
            ph[i] = pair.0.to_string();
            ph[i + 1].clear();
            ph[i + 2] = format!("{}{v}", pair.1);
            // the h of চিহ্নিত may stand with the vowel sign
            if let Some(rest) = ph.get(i + 3).and_then(|p| p.strip_prefix('h')).map(str::to_string) {
                ph[i + 3] = rest;
            }
            continue;
        }
        match (l[i], l[i + 2]) {
            ('শ', 'র' | 'ল') => ph[i] = ph[i].replace('ʃ', "s"),
            ('জ', 'ঞ') if i > 0 && l[i + 3..].starts_with(&['া', 'ন']) => ph[i + 3] = ph[i + 3].replace('a', "æ"),
            // the root of খ্যাতি keeps its æ after a prefix (বিখ্যাত like প্রখ্যাত)
            ('খ', 'য') if i > 0 && l[i + 3..].starts_with(&['া', 'ত']) => ph[i + 3] = ph[i + 3].replace('a', "æ"),
            ('র', 'য') if i > 0 => {
                if l[i - 1] != 'অ' {
                    ph[i - 1] = ph[i - 1].replace('ɔ', "o");
                }
                // বিপর্যয়: the vowel before a last য় is read
                if vow(&ph[i + 2]).is_empty() && l[i + 3..] == ['\u{09DF}'] {
                    ph[i + 2].push('ɔ');
                }
            }
            _ => {}
        }
    }
}

/// Readings the tagger picks although the spelling rules them out: an inherent vowel read as a, ɔ at the end of a longer word, ৌ without its u,
/// a syllable left without a vowel. অ after the first letter is mostly ও, always at the end of a word
/// (ছিলো, রুক্‌খো), and so is অ with a ra-phala (শ্রোম্): bn.wikipedia.org, বাংলা ধ্বনিতত্ত্ব, section on vowel change.
fn impossible(l: &[char], ph: &mut [String]) {
    let n = l.len();
    let vowel = |s: &str| s.contains(lettag::is_vowel);
    let bare = |i: usize| is_cons(l[i]) && l[i] != 'ৎ' && l.get(i + 1).is_none_or(|c| is_cons(*c) || matches!(c, 'ং' | 'ঃ'));
    // a nasal and the stop of its own place: no syllable begins with them
    let nasal = |i: usize| {
        l.get(i + 1) == Some(&'্')
            && l.get(i + 2).is_some_and(|c| match l[i] {
                'ঙ' => ('ক'..='ঘ').contains(c),
                'ঞ' => ('চ'..='ঝ').contains(c),
                'ণ' => ('ট'..='ঢ').contains(c),
                'ন' => ('ত'..='ধ').contains(c),
                'ম' => ('প'..='ভ').contains(c),
                _ => false,
            })
    };
    // the last অ of a word of two syllables or more (যুদ্ধ, উগ্র, দৃঢ়)
    let vowels = ph.iter().flat_map(|p| p.chars()).filter(|c| lettag::is_vowel(*c)).count();
    if let Some(p) = ph.iter_mut().rev().find(|p| !p.is_empty()).filter(|p| vowels > 1 && p.ends_with('ɔ')) {
        p.pop();
        p.push('o');
    }
    // some words of the dictionary are stored whole, not letter by letter
    if ph[1..].iter().all(|p| p.is_empty()) {
        return;
    }
    // ওই is oj (ওইখানে), উই- wi
    if l.starts_with(&['ও', 'ই']) && l.get(2).is_none_or(|c| is_cons(*c)) {
        ph[0] = "o".into();
        ph[1] = "j".into();
    }
    for i in 0..n {
        // অ্যা inside a word (হোয়াটসঅ্যাপ)
        if l[i..].starts_with(&['অ', '্', 'য', 'া']) {
            for p in &mut ph[i..i + 3] {
                p.clear();
            }
            ph[i + 3] = "æ".into();
            if i > 0 && is_cons(l[i - 1]) {
                ph[i - 1] = ph[i - 1].trim_end_matches(['o', 'ɔ']).into();
            }
        }
        if l[i] == 'ৌ' && !ph[i].contains('u') && ph.get(i + 1).is_none_or(|p| !p.starts_with(['u', 'w'])) {
            ph[i] = "ou".into();
        }
        if l[i] == 'অ' && l.get(i + 1).is_some_and(|c| is_cons(*c)) || bare(i) && !matches!(l[i], 'য' | '\u{09DF}') {
            ph[i] = ph[i].replace('a', if i > 0 && i + 1 == n { "" } else { "ɔ" }); // রসুল, অগ্রপথিক
        }
        if !bare(i) || i == 0 || i + 1 == n {
            continue;
        }
        let before = l[i - 1];
        let first = i < 2 || before != '্' || !vowel(&ph[i - 2]) && !vowel(&ph[i - 1]); // the vowel may stand with the first letter of a conjunct
        if l[i] == '\u{09DF}' {
            // নিয়তি nioti, প্রিয়তম, দ্বিতীয়ত; জয়ন্ত, ভয়ঙ্কর, বয়স্ক
            if matches!(before, 'ি' | 'ী') {
                ph[i] = ph[i].replace('j', "");
                if !vowel(&ph[i]) && !ph[i - 1].ends_with(['o', 'ɔ']) {
                    ph[i].push('o');
                }
            } else if is_cons(before) && (nasal(i + 1) || l[i + 1] == 'ং' || l[i + 1..].starts_with(&['স', '্', 'ক'])) && !ph[i].contains(['o', 'ɔ']) {
                ph[i] = "jo".into();
                if !vowel(&ph[i - 1]) {
                    ph[i - 1].push('ɔ');
                }
            }
        } else if first && !vowel(&ph[i]) && nasal(i + 1) {
            ph[i].push('ɔ'); // অন্তরঙ্গ, আরম্ভ
        } else if first && !vowel(&ph[i]) && l[i] == 'র' && before == '্' && i > 1 && l[i - 2] != 'র' && is_cons(l[i + 1]) {
            ph[i].push('o'); // আশ্রমে, পথভ্রষ্ট
        }
    }
}

/// One word: the tagger's reading, or the rules for a word with a letter the tagger does not know.
pub fn word(lw: &str) -> String {
    let (ls, nasal) = letters(lw);
    if ls.len() < 2 {
        return rules(lw);
    }
    let spelled = ls.iter().collect::<String>();
    if let Some(fixed) = frequent(&spelled) {
        return indic::mark_stress(fixed);
    }
    // the particles -ই and -ও follow the finished word (হলেও holeo); before them করে is the participle (করেই koɾej)
    let own = ["বই", "চই", "কসই", "নসই", "তসই"].iter().any(|e| lw.ends_with(e)) || lw.ends_with("াই") && !lw.ends_with("টাই") || lw.ends_with("ঁই");
    if let Some(w) = lw.strip_suffix(['ই', 'ও']).filter(|w| !own && w.chars().count() > 2) {
        let mut ph = word(w);
        if FINITE_OR_PARTICIPLE.contains(&w) {
            ph = ph.replacen('ɔ', "o", 1);
        }
        let end = if lw.ends_with('ও') { &"o"[ph.ends_with('o') as usize..] } else if ph.ends_with(lettag::is_vowel) { "j" } else { "i" };
        return ph + end;
    }
    let Some(ph) = tagger().read(&spelled) else { return rules(lw) };
    let mut ph: Vec<String> = ph.iter().map(|p| p.to_string()).collect();
    conjuncts(&spelled, &ls, &mut ph);
    impossible(&ls, &mut ph);
    let form = noun(&spelled);
    if let Some((stem, ending, _)) = form {
        // the first vowel is the noun's (before an ending that nothing else ends in), and o in a later syllable of either reading is right
        let whole = |p: &[String]| p[1..].iter().all(|p| p.is_empty()); // stored as a word, not letter by letter
        let base: Vec<String> = tagger().read(stem).unwrap_or_default().iter().map(|p| p.to_string()).collect();
        let base = if base.is_empty() || whole(&base) || whole(&ph) { Vec::new() } else { base };
        let (mut first, sure) = (true, matches!(ending, "ের" | "দের" | "কে" | "টা") || ending == "টি" && stem.ends_with(is_cons));
        for (p, b) in ph.iter_mut().zip(&base).take(stem.chars().count() - 1) {
            if p.contains('ɔ') && b.contains('o') && (!first || sure) {
                *p = p.replace('ɔ', "o");
            } else if first && sure && p.contains('o') && b.contains('ɔ') {
                *p = p.replace('o', "ɔ");
            }
            first &= !p.contains(lettag::is_vowel);
        }
    }
    // -অয় of a later syllable is ɔj (অভিনয়, বিদ্যালয়ের), and -ায় always has its j
    let end = form.map_or(spelled.as_str(), |(s, ..)| s).chars().count();
    if end > 2 && ls[end - 1] == '\u{09DF}' {
        if is_cons(ls[end - 2]) && ph[..end - 2].iter().any(|p| p.contains(lettag::is_vowel)) {
            // the vowel may stand with an earlier letter (সমন্বয়, stored as one word)
            let k = (0..end - 1).rev().find(|k| !ph[*k].is_empty()).unwrap_or(0);
            let at = ph[k].trim_end_matches('j').len();
            if ph[k][..at].ends_with('o') {
                ph[k].replace_range(at - 1..at, "ɔ");
            } else if !ph[k][..at].ends_with('ɔ') {
                ph[k].insert(at, 'ɔ');
            }
            if ls.get(end) == Some(&'ে') {
                ph[end - 1].clear();
            }
        } else if ls[end - 2] == 'া' && end == ls.len() && ph[end - 1].is_empty() && ph[end - 2].ends_with('a') {
            ph[end - 1].push('j');
        }
    }
    if raised(&spelled, &ls) {
        if let Some(p) = ph.iter_mut().find(|p| p.chars().any(lettag::is_vowel)) {
            if let Some(k) = p.find(lettag::is_vowel).filter(|k| p[*k..].starts_with('ɔ')) {
                p.replace_range(k..k + 'ɔ'.len_utf8(), "o");
            }
        }
    }
    if OPEN_E.contains(&spelled.as_str()) {
        if let Some(p) = ph.iter_mut().find(|p| p.contains(lettag::is_vowel)) {
            *p = p.replacen('e', "æ", 1);
        }
    }
    let hand = |w: &str| NOUNS.iter().find(|(n, _)| *n == w).map(|(_, p)| *p);
    if let Some(fixed) = hand(&spelled).map(str::to_string).or_else(|| form.and_then(|(s, _, e)| hand(s).map(|p| if e.starts_with('e') { p.trim_end_matches(['o', 'j']).to_string() + e } else { p.to_string() + e }))) {
        return indic::mark_stress(&fixed);
    }
    // how many letters from the start read স as ʃ
    let native = if spelled.starts_with("সদস্য") { 3 } else { native_s(&spelled) as usize };
    let inside = |i: usize| i > 0 && !spelled.starts_with("মিস") && NATIVE_S_INSIDE.iter().any(|s| ls[i..].iter().copied().take(s.chars().count()).eq(s.chars()));
    let mut out = String::with_capacity(lw.len() + 4);
    for (i, ((p, c), n)) in ph.iter().zip(&ls).zip(&nasal).enumerate() {
        // the source writes ড় ঢ় as r
        match c {
            '\u{09DC}' => out.push_str(&p.replace('ɾ', "ɽ")),
            '\u{09DD}' => out.push_str(&p.replace('ɾ', "ɽʰ")),
            // বিষয় keeps its ɔ before every ending (বিষয়ে biʃɔe, বিষয়টি)
            'ষ' if i == 2 && spelled.starts_with("বিষ\u{09DF}") => out.push_str("ʃɔ"),
            'ষ' => out.push_str(&p.replace('s', "ʃ")),
            // অস্ত্রের, স্ট্রিট
            'স' if ls[i + 1..].starts_with(&['্', 'ত']) || ls[i + 1..].starts_with(&['্', 'ট']) => out.push_str(&p.replace('ʃ', "s")),
            'স' if i < native || inside(i) => out.push_str(&p.replace('s', "ʃ")),
            _ => out.push_str(p),
        }
        // and leaves out nasal vowels: the tilde of a chandrabindu goes on the vowel before it
        if *n {
            if let Some((k, v)) = out.char_indices().rfind(|(_, c)| c.is_alphabetic()) {
                if "aeiouɔæ".contains(v) {
                    out.insert(k + v.len_utf8(), '\u{0303}');
                }
            }
        }
    }
    indic::mark_stress(&lettag::doubled_aspirates(&out))
}

/// The rules alone.
fn rules(lw: &str) -> String {
    // অ্যা is the vowel æ (অ্যাপ ˈæp, অ্যানিমেশন): swapped for a Latin marker the decoder passes through
    // র‍্যা (ra, ZWJ, ya-phala: র‍্যাব, র‍্যাঙ্ক) is ɾæ; the ZWJ is dropped by the decoder, so it is marked here
    let w = lw.replace('ৎ', "ত্").replace("অ্যা", "æ").replace("র\u{200d}্যা", "ɾæ");
    let mut u = indic::decode(&w, indic::BENG);
    u.retain(|x| matches!(x, U::Other('æ' | 'ɾ')) || !matches!(x, U::Other(_)));
    if !u.iter().any(|x| matches!(x, U::C { .. } | U::V(_) | U::Other('æ'))) {
        return String::new();
    }
    let n = u.len();
    let mut keep = vec![true; n];
    let nuc = |u: &Vec<U>, j: usize| matches!(u[j], U::V(_) | U::Inh | U::Other('æ'));
    if n >= 2 && u[n - 1] == U::Inh && (0..n - 1).any(|j| nuc(&u, j)) {
        let i = n - 1;
        let cluster = i >= 3 && u[i - 2] == U::Vir;
        let nasal = i >= 2 && matches!(u[i - 2], U::Anu);
        // -ীয় and -িত keep it (জাতীয় dʒatijo, অকম্পিত okompito: 35 / 0 and 60 / 11 in the gold)
        let suffix = (i >= 2 && matches!(u[i - 1], U::C { off: 0x2F, nukta: true }) && matches!(u[i - 2], U::V(0x140)))
            || (i >= 2 && matches!(u[i - 1], U::C { off: 0x24, .. }) && matches!(u[i - 2], U::V(0x13F)));
        // frequent words that keep a final ɔ although it follows a single consonant (the gold: ছিল ʧʰilo, গত ɡoto)
        let lexical = lw.ends_with("ছিল") || matches!(lw, "গত" | "এত" | "কত" | "যেন" | "ছোট" | "দ্রুত" | "অন্যতম");
        if !cluster && !(nasal && !matches!(u[i - 1], U::C { off: 0x15, .. })) && !suffix && !lexical && matches!(u[i - 1], U::C { .. }) {
            keep[i] = false;
        }
    }
    // an inherent vowel right before a word-final independent ও is not read: the ও is the vowel (আরও aɾo)
    if n >= 3 && u[n - 1] == U::V(0x13) && u[n - 2] == U::Inh && matches!(u[n - 3], U::C { .. }) {
        keep[n - 2] = false;
    }
    // medial: the inherent vowel of the second syllable goes in VC_CV (করতে korte, আমরা amra, সরকার ʃorkar)
    for i in 1..n {
        if u[i] != U::Inh || !keep[i] || i == n - 1 || !matches!(u[i - 1], U::C { .. }) {
            continue;
        }
        // a word-initial অ does not open the VC_CV frame: অকচা okotʃa keeps its second syllable (33 of 33 in the gold)
        let before = (0..i).filter(|&j| matches!(u[j], U::Other('æ')) || (matches!(u[j], U::V(_)) && !(j == 0 && u[0] == U::V(0x05))) || (u[j] == U::Inh && keep[j])).count();
        if before == 0 || before != 1 {
            continue;
        }
        if i >= 2 && u[i - 2] == U::Vir {
            continue;
        }
        if matches!(u.get(i + 1), Some(U::C { .. })) && matches!(u.get(i + 2), Some(U::V(_)) | Some(U::Inh)) {
            if u[i + 2] == U::Inh && !keep[i + 2] {
                continue;
            }
            keep[i] = false;
        }
    }
    let mut segs: Vec<Seg> = Vec::new();
    let mut i = 0;
    while i < n {
        match &u[i] {
            U::C { off, nukta } => {
                // ক্ষ kkʰ, জ্ঞ ɡɡ
                if !*nukta && i + 2 < n && u[i + 1] == U::Vir {
                    if let U::C { off: o2, .. } = u[i + 2] {
                        if *off == 0x15 && o2 == 0x37 {
                            // word-initially the conjunct is one kʰ, not a long kkʰ (ক্ষমা kʰɔma)
                            if !segs.is_empty() {
                                segs.push(c("k"));
                            }
                            segs.push(c("kʰ"));
                            i += 3;
                            // a ya-phala after the cluster is silent (লক্ষ্য lokkʰo)
                            if u.get(i) == Some(&U::Vir) && matches!(u.get(i + 1), Some(U::C { off: 0x2F, nukta: false })) {
                                i += 2;
                            }
                            continue;
                        }
                        // জ্ঞ: one ɡ word-initially, ɡɡ inside; a following া is æ (জ্ঞান ɡæn, বিজ্ঞান biɡɡæn)
                        if *off == 0x1C && o2 == 0x1E {
                            if !segs.is_empty() {
                                segs.push(c("ɡ"));
                            }
                            segs.push(c("ɡ"));
                            i += 3;
                            if matches!(u.get(i), Some(U::V(0x13E))) {
                                segs.push(Seg { ph: "æ".into(), vowel: true, inh: false });
                                i += 1;
                            }
                            continue;
                        }
                        // ya-phala: the consonant doubles (word-initially it does not, and the vowel is æ)
                        if o2 == 0x2F && *off == 0x30 {
                            segs.push(c("ɾ"));
                            segs.push(c("ɟ"));
                            i += 3;
                            continue;
                        }
                        // after a cluster (স্থ্য, ন্ধ্যা) the ya-phala is silent: no doubling, া stays a
                        if o2 == 0x2F && i >= 1 && u[i - 1] == U::Vir {
                            segs.push(c(cons(*off, false)));
                            i += 3;
                            continue;
                        }
                        if o2 == 0x2F {
                            let initial = segs.is_empty();
                            let ph = cons(*off, false);
                            segs.push(c(ph));
                            if !initial {
                                segs.push(c(ph));
                            }
                            // া after it is æ, and so is the inherent vowel of a word-initial C্য (ব্যবহার bæbɔhar)
                            if initial && matches!(u.get(i + 3), Some(U::V(0x13E))) {
                                segs.push(Seg { ph: "æ".into(), vowel: true, inh: false });
                                i += 4;
                            } else if initial && matches!(u.get(i + 3), Some(U::Inh)) {
                                segs.push(Seg { ph: "æ".into(), vowel: true, inh: false });
                                i += 4;
                            } else {
                                i += 3;
                            }
                            continue;
                        }
                        // ba-phala after a consonant is not read; the consonant doubles inside the word (বিশ্ব biʃʃo,
                        // স্বাধীন ʃadʰin, দ্বারা daɾa); it stays b after ম, ব, হ, the ref র (সর্ব ʃɔɾbo), after ৎ
                        // (কৎবেল) and in উদ্ব (উদ্বেগ)
                        let ud = *off == 0x26 && i == 1 && matches!(u[0], U::V(0x09));
                        let khanda = *off == 0x24 && lw.contains("ৎব");
                        if o2 == 0x2C && !matches!(*off, 0x2E | 0x2C | 0x30 | 0x31 | 0x39) && !ud && !khanda {
                            let ph = cons(*off, false);
                            // doubled only after a vowel, not as the last letter of a longer cluster (উচ্ছ্বাস)
                            if !segs.is_empty() && !(i >= 1 && u[i - 1] == U::Vir) {
                                segs.push(c(ph));
                            }
                            segs.push(c(ph));
                            i += 3;
                            continue;
                        }
                        // स before a dental / labial in a conjunct is s
                        if *off == 0x38 && matches!(o2, 0x24 | 0x25 | 0x28 | 0x32 | 0x2E | 0x2A | 0x2B | 0x30) {
                            segs.push(c("s"));
                            i += 2;
                            continue;
                        }
                        // identical letters: one long consonant
                        if *off == o2 {
                            segs.push(c(cons(*off, false)));
                            segs.push(c(cons(*off, false)));
                            i += 3;
                            continue;
                        }
                    }
                }
                // য় between vowels: after ি it replaces the vowel by a glide (নিয়ে nje), after ে ɔ it is silent
                if *nukta && *off == 0x2F && matches!(segs.last(), Some(s) if s.vowel) {
                    let prev = segs.last().map(|s| s.ph.clone()).unwrap_or_default();
                    // word-final য় is the glide j after any vowel (হয় hɔj, সময় ʃɔmɔj, দেয় dej, প্রিয় pɾij)
                    let final_pos = i + 1 == n || (i + 2 == n && u[i + 1] == U::Inh);
                    // before a consonant (its own vowel not read) it is the glide j too (হয়তো hɔjto)
                    let coda = prev != "i" && (matches!(u.get(i + 1), Some(U::C { .. }) | Some(U::Vir)) || (u.get(i + 1) == Some(&U::Inh) && !keep[i + 1]));
                    if final_pos || coda {
                        segs.push(c("j"));
                    } else if prev == "i" && segs.len() > 1 {
                        segs.pop();
                        segs.push(c("j"));
                    } else if prev == "i" {
                        segs.push(c("j"));
                    } else if prev != "a" {
                        // silent after e / ɔ / o
                    } else {
                        segs.push(c("j"));
                    }
                    // an inherent vowel after য় (not followed by a sign) is read
                    i += 1;
                    continue;
                }
                segs.push(c(cons(*off, *nukta)));
            }
            U::Inh => {
                if keep[i] {
                    segs.push(Seg { ph: "ɔ".into(), vowel: true, inh: true });
                }
            }
            U::V(v) => {
                let ph = vowel(*v);
                let after_vowel = matches!(segs.last(), Some(s) if s.vowel);
                // independent ই / ও after a vowel is a glide (এই ej, ভিডিও bʰidjo); ওয় is w (পাওয়া pawa)
                if *v < 0x100 && after_vowel && ph == "i" {
                    segs.push(c("j"));
                } else if *v == 0x13 && matches!(u.get(i + 1), Some(U::C { off: 0x2F, nukta: true })) {
                    segs.push(c("w"));
                    i += 2;
                    continue;
                } else if *v == 0x13 && after_vowel && matches!(segs.last(), Some(s) if s.ph == "i") {
                    segs.push(c("j"));
                    segs.push(Seg { ph: ph.to_string(), vowel: true, inh: false });
                } else {
                    segs.push(Seg { ph: ph.to_string(), vowel: true, inh: ph == "ɔ" });
                }
            }
            U::Anu => segs.push(c("ŋ")),
            U::Cand => {
                if let Some(l) = segs.last_mut() {
                    if l.vowel {
                        l.ph.push('\u{0303}');
                    }
                }
            }
            U::Vis => segs.push(c("h")),
            U::Other('æ') => segs.push(Seg { ph: "æ".into(), vowel: true, inh: false }),
            U::Other('ɾ') => segs.push(c("ɾ")),
            U::Vir | U::Other(_) => {}
        }
        i += 1;
    }
    // vowel harmony: an ɔ becomes o before a high vowel (right to left, so it chains)
    let vi: Vec<usize> = (0..segs.len()).filter(|&j| segs[j].vowel).collect();
    for k in (0..vi.len()).rev() {
        if !segs[vi[k]].inh {
            continue;
        }
        let next = vi.get(k + 1).map(|&j| segs[j].ph.trim_end_matches('\u{0303}').to_string());
        let high = |p: &Option<String>| matches!(p.as_deref(), Some("i") | Some("u"));
        if high(&next) {
            segs[vi[k]].ph = "o".into();
        }
    }
    // a two-syllable CɔCɔC word with one consonant between the vowels reads its second ɔ as o (গরম ɡɔɾom, খবর kʰɔbor,
    // নকল nɔkol), not before a final glide (সময় ʃɔmɔj) and not after a word-initial অ (অটল ɔʈɔl, অখল)
    if vi.len() == 2 && vi[0] > 0 && vi[1] == vi[0] + 2 && vi[1] + 2 == segs.len() && segs[vi[0]].ph == "ɔ" && segs[vi[1]].inh && segs[vi[1]].ph == "ɔ" && segs[vi[1] + 1].ph != "j" {
        segs[vi[1]].ph = "o".into();
    }
    // a final retained inherent vowel after a conjunct is o
    if let Some(l) = segs.last_mut() {
        if l.inh && l.ph == "ɔ" && vi.len() > 1 {
            l.ph = "o".into();
        }
    }
    // espeak puts the mark right before the first vowel, after the onset (ভারত bʰˈaɾo, not ˈbʰaɾo)
    if let Some(f) = segs.iter_mut().find(|s| s.vowel) {
        f.ph.insert(0, 'ˈ');
    } else if let Some(f) = segs.first_mut() {
        f.ph.insert(0, 'ˈ');
    }
    segs.iter().map(|s| s.ph.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Bn)
    }

    #[test]
    fn participle_or_finite() {
        let g = G2p::new(None);
        assert_eq!(g.phonemize("সে কাজ করে।", Lang::Bn), "ʃˈe kˈaɟ kˈɔɾe.");
        assert_eq!(g.phonemize("সে কাজ করে না", Lang::Bn), "ʃˈe kˈaɟ kˈɔɾe nˈa");
        assert_eq!(g.phonemize("কাজ করে বাড়ি যায়", Lang::Bn), "kˈaɟ kˈoɾe bˈaɽi ɟˈaj");
    }

    #[test]
    fn frequent_words() {
        // স is ʃ in native stems, s in loans
        for (w, e) in [("সময়", "ʃˈɔmɔj"), ("সে", "ʃˈe"), ("সদস্য", "ʃˈɔdoʃʃo"), ("সিস্টেম", "sˈisʈem"), ("এমন", "ˈæmon"), ("হলে", "hˈole"), ("বিষয়ে", "bˈiʃɔe")] {
            assert_eq!(p(w), e, "{w}");
        }
        // chandrabindu and ড় are put back from the spelling
        assert_eq!(p("চাঁদ"), "ʧˈa\u{303}d");
        assert_eq!(p("বাড়ি"), "bˈaɽi");
    }

    #[test]
    fn school_grammar() {
        // the pronunciations of the school grammar and of Tagore's rules (see raised, conjuncts)
        for (w, e) in [
            ("পক্ষ", "pˈokkʰo"), ("লক্ষ", "lˈokkʰo"), ("বক্তৃতা", "bˈoktɾita"), ("বন্যা", "bˈonna"), ("মর্যাদা", "mˈoɾɟada"), ("অধ্যক্ষ", "ˈoddʰokkʰo"), ("মন", "mˈon"),
            ("পড়ুন", "pˈoɽun"), ("সৌন্দর্য", "ʃˈoundoɾɟo"), ("ব্রাহ্মণ", "bɾˈamhon"), ("চিহ্ন", "ʧˈinho"), ("চিহ্নিত", "ʧˈinhito"), ("আহ্বান", "ˈaobʰan"), ("জিহ্বা", "ɟˈiubʰa"), ("বিদ্বান", "bˈiddan"),
            ("পদ্ম", "pˈɔddo"), ("বিজ্ঞান", "bˈiɡɡæn"), ("প্রতিজ্ঞা", "pɾˈotiɡɡa"), ("শ্রমিক", "sɾˈomik"), ("অতঃপর", "ˈɔtoppɔɾ"), ("দুঃখ", "dˈukkʰo"), ("নিজস্ব", "nˈiɟoʃʃo"),
            // a negative অ-, the prefix স-, a য় after a ra-phala and loans keep ɔ
            ("অক্ষম", "ˈɔkkʰɔm"), ("সক্ষম", "ʃˈɔkkʰom"), ("ক্রয়", "kɾˈɔj"), ("কমিটি", "kˈɔmiʈi"), ("হল্যান্ড", "hˈɔlænɖ"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    /// Readings the tagger gives and the spelling rules out (see `impossible`).
    #[test]
    fn impossible_readings() {
        for (w, e) in [
            ("ওই", "ˈoj"), ("ওইখানে", "ˈojkʰane"), ("যুদ্ধ", "ɟˈuddʰo"), ("উগ্র", "ˈuɡɾo"), ("নিয়তি", "nˈioti"), ("প্রিয়তম", "pɾˈiotɔm"), ("জয়ন্ত", "ɟˈɔjonto"), ("ভয়ঙ্কর", "bʰˈɔjoŋkɔɾ"),
            ("আশ্রমে", "ˈasɾome"), ("গেছে", "ɡˈæʧʰe"), ("গেলো", "ɡˈælo"), ("বিখ্যাত", "bˈikkʰæto"), ("খেলা", "kʰˈæla"), ("দেখে", "dˈekʰe"), ("হোয়াটসঅ্যাপ", "hˈoaʈsæp"), ("সাংবাদিক", "ʃˈaŋbadik"), ("সোনা", "ʃˈona"), ("সিঁড়ি", "ʃˈi\u{303}ɽi"), ("একসাথে", "ˈækʃatʰe"),
            // the first অ and a word of one syllable keep ɔ; loans keep their own first letters
            ("স্ব", "ʃˈɔ"), ("উইকি", "wˈiki"), ("সিলেট", "sˈileʈ"), ("সালাম", "sˈalam"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn endings() {
        // an ending keeps the vowels of its noun, -অয় is ɔj, and -ই -ও follow the finished word
        for (w, e) in [
            ("নির্বাচনের", "nˈiɾbaʧoneɾ"), ("শিক্ষকদের", "ʃˈikkʰokdeɾ"), ("আনন্দের", "ˈanondeɾ"), ("সময়টা", "ʃˈɔmɔjʈa"), ("কমিটি", "kˈɔmiʈi"), ("অভিনয়", "ˈobʰinɔj"),
            ("বিদ্যালয়ে", "bˈiddalɔe"), ("সমন্বয়", "ʃˈɔmonnɔj"), ("তালিকায়", "tˈalikaj"), ("হলেও", "hˈoleo"), ("করেই", "kˈoɾej"), ("সময়ই", "ʃˈɔmɔji"), ("লড়াই", "lˈɔɽaj"), ("অস্ত্রের", "ˈɔstɾeɾ"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn hyphens() {
        assert_eq!(p("ধন-সম্পদ"), format!("{} {}", p("ধন"), p("সম্পদ")));
        // a suffix stays on its word
        assert_eq!(p("করিম-এর").split(' ').count(), 1);
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("হয়", "hˈɔj"),
            ("নয়", "nˈɔj"),
            ("সময়", "ʃˈɔmɔj"),
            ("দেয়", "dˈæj"),
            ("প্রিয়", "pɾˈio"),
            ("অ্যাপ", "ˈæp"),("আগ", "ˈaɡ"), ("ছিল", "ʧʰˈilo"), ("করতে", "kˈoɾte"), ("এই", "ˈej"), ("ব্যবহার", "bˈæbohaɾ"), ("নিয়ে", "nˈie"), ("পাওয়া", "pˈawa"),
            ("আরও", "ˈaɾo"), ("হয়তো", "hˈɔjto"), ("বিশ্ব", "bˈiʃʃo"), ("দ্বারা", "dˈaɾa"), ("সর্ব", "ʃˈɔɾbo"), ("গরম", "ɡˈɔɾom"), ("সরকারী", "ʃˈɔɾkaɾi"), ("অটল", "ˈɔʈol")] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    /// The letter rules (used for a word with a letter the tagger does not know): a ya-phala after a cluster is silent;
    /// জ্ঞ is ɡ word-initially, ɡɡ inside, and makes a following া æ.
    #[test]
    fn letter_rules() {
        for (w, e) in [("স্বাস্থ্য", "ʃˈastʰo"), ("সন্ধ্যা", "ʃˈɔndʰa"), ("দক্ষ্য", "dˈɔkkʰo"), ("জ্ঞান", "ɡˈæn"), ("বিজ্ঞান", "bˈiɡɡæn")] {
            assert_eq!(crate::fold::fold(&super::rules(w)), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, e) in [
            (0, "শূন্য"),
            (21, "একুশ"),
            (100, "এক শো"),
            (1_000_000_009, "এক শো কোটি নয়"),
            (117_055_051_760, "এগারো হাজার সাত শো পাঁচ কোটি পঞ্চাশ লাখ একান্ন হাজার সাত শো ষাট"),
            (101, "এক শো এক"),
            (2024, "দুই হাজার চব্বিশ"),
            (100000, "এক লাখ"),
            (12345678, "এক কোটি তেইশ লাখ পঁয়তাল্লিশ হাজার ছয় শো আটাত্তর"),
            (999999999, "নিরানব্বই কোটি নিরানব্বই লাখ নিরানব্বই হাজার নয় শো নিরানব্বই"),
        ] {
            assert_eq!(super::cardinal(n).join(" "), e, "{n}");
        }
        // never empty, never a panic, however large
        assert!(!super::cardinal(u128::MAX).is_empty());
        // the number words and symbols reach the phonemes (they were dropped when cardinal returned digits)
        assert!(!p("5").is_empty() && !p("2024").is_empty() && !p("20%").is_empty() && !p("$5").is_empty());
        assert_eq!(super::symbol('%'), Some("শতাংশ"));
        assert!(p("3.14").split(' ').count() >= 3);
    }
}
