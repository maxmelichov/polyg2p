//! Hungarian grapheme-to-phoneme rules, espeak-style notation.
//!
//! Hungarian spelling is phonemic apart from the consonant sandhi, so this is
//! rules only: vowel length by accent, the digraphs/trigraphs (`sz zs cs dzs gy
//! ty ny ly dz`) and their doubled forms (`ssz ggy nny…`), long consonants,
//! regressive voicing assimilation, j-assimilation (`tj → cː`, `dj → ɟː`,
//! `lj → jj`, `nj → ɲɲ`), sibilant assimilation (`ts → tʃː`, `tsz → tsː`,
//! `zs+s → ʃʃ`), degemination next to another consonant, the `egy-` words with
//! a long `ɟː`, and fixed initial stress.
//!
//! Notation follows espeak-ng's `hu` voice: `a` is `ɑ`, `á` is `aː`, `e` is
//! `ɛ`, `é` is `eː`, `ö ő ü ű` are `ø øː y yː`; `gy ty ny ly` are `ɟ c ɲ j`;
//! `sz s zs cs c dz dzs` are `s ʃ ʒ tʃ ts dz dʒ`; long stops, affricates and
//! palatals carry `ː` (`tː ɟː tsː`), long fricatives and sonorants are written
//! double (`ss ll ɲɲ`); `ˈ` stands right before the first vowel (`nˈɛm`,
//! `brˈinɡɑ`, `ˈɑz`). espeak lowers ~a quarter of all words to `ˌ` from a
//! word list; we always write the primary mark.

use crate::Out;

pub const IMPLEMENTED: bool = true;
/// "3,5" is read "három egész öt tized"; the comma word is "egész".
pub const DECIMAL: &str = "egész";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "ɑ", "beː", "tseː", "deː", "ɛ", "ɛff", "ɡeː", "haː", "i", "jeː", "kaː", "ɛll", "ɛmm", "ɛnn", "o", "peː", "ku",
    "ɛrr", "ɛʃʃ", "teː", "u", "veː", "duplɑveː", "iks", "ipsilon", "zeː",
]);

/// Words whose final written `h` is silent (méh, cseh…); it is pronounced in
/// suffixed forms (méhek).
const SILENT_H: &[&str] = &["méh", "cseh", "juh", "düh", "pléh", "rüh", "céh", "oláh", "keh"];

/// `egy` + vowel-initial suffix: short `ɟ` (otherwise the stem has a long `ɟː`:
/// egyik, egyet, együtt, egyes).
const EGY_SHORT: &[&str] = &[
    "egyedül", "egyedi#", "egyed#", "egyetem", "egyen", "egyén", "egyel", "egyéb", "egyeb", "egyip", "egyél#", "egye#",
];

/// Prefixes and number words before `egy` that keep its long `ɟː` (tizenegy,
/// huszonegy, mindegyik, megegyezik, mintegy).
const EGY_PREFIX: &[&str] = &[
    "tizen", "huszon", "harminc", "negyven", "ötven", "hatvan", "hetven", "nyolcvan", "kilencven", "száz", "ezer",
    "mind", "meg", "bele", "össze", "ki", "mint",
];

/// Abbreviations read as full words.
pub(crate) const ABBREV: &[(&str, &str)] = &[
    ("db", "darab"), ("kb", "körülbelül"), ("pl", "például"), ("stb", "satöbbi"), ("ill", "illetve"),
    ("ún", "úgynevezett"), ("ui", "ugyanis"), ("ld", "lásd"), ("vö", "vesd össze"), ("vmi", "valami"),
    ("vki", "valaki"), ("vhol", "valahol"), ("vmit", "valamit"), ("vkit", "valakit"), ("km", "kilométer"),
    ("kg", "kilogramm"), ("dkg", "dekagramm"), ("cm", "centiméter"), ("mm", "milliméter"), ("dl", "deciliter"),
    ("ft", "forint"), ("dr", "doktor"), ("kft", "káefté"), ("zrt", "zérté"), ("nyrt", "ennyérté"), ("bt", "béti"),
    ("szt", "szent"), ("am", "amúgy"),
    ("ea", "előadás"), ("tkp", "tulajdonképpen"), ("sztm", "szerintem"),
    ("ker", "kerület"), ("pu", "pályaudvar"), ("isk", "iskola"), ("ált", "általános"), ("kb", "körülbelül"),
    ("uő", "ugyanő"), ("ua", "ugyanaz"), ("hrsz", "helyrajzi szám"), ("ny", "enny"), ("ly", "ejj"),
    ("cs", "csé"), ("sz", "essz"), ("zs", "zsé"), ("gy", "gyé"), ("ty", "tyé"), ("dz", "dzé"), ("dzs", "dzsé"),
];

/// Historical name spellings and other words the rules cannot read.
const PHON: &[(&str, &str)] = &[
    ("pech", "pˈɛxː"),
    ("kossuth", "kˈoʃut"), ("batthyány", "bˈɑcːaːɲ"), ("thököly", "tˈøkøji"), ("dessewffy", "dˈɛʒøːfi"),
    ("weöres", "vˈørøʃ"), ("eötvös", "ˈøtvøʃ"), ("gaál", "ɡˈaːl"), ("soós", "ʃˈoːʃ"), ("kiss", "kˈiʃ"),
    ("papp", "pˈɑp"), ("vass", "vˈɑʃ"), ("tóth", "tˈoːt"), ("horváth", "hˈorvaːt"), ("németh", "nˈeːmɛt"),
    ("rácz", "rˈaːts"), ("takáts", "tˈɑkaːtʃ"), ("babits", "bˈɑbitʃ"), ("móricz", "mˈoːrits"),
    ("czuczor", "tsˈutsor"), ("zichy", "zˈitʃi"), ("széchenyi", "sˈeːtʃeːɲi"), ("széchényi", "sˈeːtʃeːɲi"),
    ("madách", "mˈɑdaːtʃ"), ("forgách", "fˈorɡaːtʃ"), ("kisebb", "kˈiʃʃɛbː"), ("ahhoz", "ˈɑhoz"),
    ("ehhez", "ˈɛhɛz"), ("hadd", "hˈɑd"), ("new", "njˈuː"), ("york", "jˈork"),
    ("the", "dø"), ("of", "ɑf"), ("and", "ɛnd"), ("facebook", "fˈeːjsbuk"), ("google", "ɡˈuːɡli"),
    ("youtube", "jˈutuːb"), ("twitter", "tvˈitːɛr"), ("online", "ˈonlaːjn"), ("show", "ʃˈoː"), ("ok", "ˈok"),
    ("okay", "ˈoːkeː"), ("e-mail", "ˈiːmɛjl"), ("email", "ˈiːmɛjl"), ("mail", "mˈɛjl"),
    ("klub", "klˈubː"), ("kösz", "kˈøss"), ("pizza", "pˈidzːɑ"), ("pizzát", "pˈidzːaːt"), ("pizzák", "pˈidzːaːk"),
    ("pizzéria", "pidzːˈeːriɑ"), ("rock", "rˈokː"), ("chip", "tʃˈip"), ("chips", "tʃˈips"), ("western", "vˈɛstɛrn"),
    ("stroke", "strˈoːk"), ("boy", "bˈoj"), ("cowboy", "kˈovboj"), ("bitcoin", "bˈitkojn"), ("podcast", "pˈotkɑst"),
    ("design", "dizˈaːjn"), ("pendrive", "pˈɛndraːjv"), ("blues", "blˈuːz"), ("fair", "fˈɛr"), ("thai", "tˈaːj"),
    ("house", "hˈɑuz"), ("musical", "mjˈuzikɛl"), ("baseball", "bˈeːzboːl"), ("halloween", "hˈɛloviːn"),
    ("rap", "rˈɛp"), ("puzzle", "pˈaːzɛl"), ("washington", "vˈɑʃinkton"), ("washingtoni", "vˈɑʃinktoni"),
    ("workshop", "vˈørkʃop"), ("soul", "sˈoːl"), ("go", "ɡˈoː"), ("texas", "tˈɛksɑs"), ("texasi", "tˈɛksɑsi"),
    ("web", "vˈɛb"), ("weboldal", "vˈɛboldɑl"), ("windows", "vˈindoːz"), ("microsoft", "mˈɑjkrosoft"),
    ("free", "frˈiː"), ("team", "tˈiːm"), ("design", "dizˈɑjn"), ("business", "bˈiznis"),
    ("manager", "mˈɛnɛdʒɛr"), ("live", "lˈɑjv"), ("like", "lˈɑjk"), ("cool", "kˈuːl"), ("jazz", "dʒˈɛz"),
    ("whisky", "vˈiski"), ("quiz", "kvˈiz"), ("baby", "bˈeːbi"), ("party", "pˈaːrti"), ("sexy", "sˈɛksi"),
    ("hobby", "hˈobːi"), ("hobbi", "hˈobːi"), ("szexi", "sˈɛksi"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Vowel,
    /// nasal, liquid, glide
    Son,
    /// obstruent: `voiced`, and whether it triggers assimilation (v and h don't)
    Obs { voiced: bool },
}

#[derive(Clone, Copy, Debug)]
struct Seg {
    ph: &'static str,
    kind: Kind,
    long: bool,
}

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'á' | 'e' | 'é' | 'i' | 'í' | 'o' | 'ó' | 'ö' | 'ő' | 'u' | 'ú' | 'ü' | 'ű')
}

fn seg(ph: &'static str) -> Seg {
    let kind = match ph {
        "ɑ" | "aː" | "ɛ" | "eː" | "i" | "iː" | "o" | "oː" | "ø" | "øː" | "u" | "uː" | "y" | "yː" => Kind::Vowel,
        "m" | "n" | "ɲ" | "l" | "r" | "j" => Kind::Son,
        "b" | "d" | "ɡ" | "v" | "z" | "ʒ" | "dz" | "dʒ" | "ɟ" => Kind::Obs { voiced: true },
        _ => Kind::Obs { voiced: false },
    };
    Seg { ph, kind, long: false }
}

fn voiced_of(ph: &str) -> &'static str {
    match ph {
        "p" => "b",
        "t" => "d",
        "k" => "ɡ",
        "f" => "v",
        "s" => "z",
        "ʃ" => "ʒ",
        "ts" => "dz",
        "tʃ" => "dʒ",
        "c" => "ɟ",
        "b" => "b",
        "d" => "d",
        "ɡ" => "ɡ",
        "v" => "v",
        "z" => "z",
        "ʒ" => "ʒ",
        "dz" => "dz",
        "dʒ" => "dʒ",
        "ɟ" => "ɟ",
        "h" => "h",
        _ => "",
    }
}

fn voiceless_of(ph: &str) -> &'static str {
    match ph {
        "b" => "p",
        "d" => "t",
        "ɡ" => "k",
        "v" => "f",
        "z" => "s",
        "ʒ" => "ʃ",
        "dz" => "ts",
        "dʒ" => "tʃ",
        "ɟ" => "c",
        "p" => "p",
        "t" => "t",
        "k" => "k",
        "f" => "f",
        "s" => "s",
        "ʃ" => "ʃ",
        "ts" => "ts",
        "tʃ" => "tʃ",
        "c" => "c",
        "h" => "h",
        _ => "",
    }
}

/// Phonemize one lower-case word (no context).
pub fn word(w: &str) -> String {
    if let Some((_, ph)) = PHON.iter().find(|(k, _)| *k == w) {
        return ph.to_string();
    }
    // hyphenated compounds and numbers: each part keeps its own stress, except a
    // case suffix after a hyphen (BKV-nál, 25-től), which is glued unstressed
    if w.contains('-') {
        let mut out = String::new();
        for part in w.split('-') {
            // Mary-t: the ending of the object
            if part == "t" && !out.is_empty() {
                out += if out.ends_with('t') { "" } else { "t" }; // croissant-t
                continue;
            }
            let p = word(part);
            if p.is_empty() {
                continue;
            }
            if !out.is_empty() && SUFFIXES.contains(&part) {
                out.extend(p.chars().filter(|&c| c != 'ˈ' && c != 'ˌ'));
            } else {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&p);
            }
        }
        return out;
    }
    let lw: String = w.chars().filter(|c| crate::chars::letter(*c)).collect();
    if lw.is_empty() {
        return String::new();
    }
    if let Some((_, ph)) = PHON.iter().find(|(k, _)| *k == lw) {
        return ph.to_string();
    }
    if let Some(full) = crate::memo::paired!(&lw, &'static str, ABBREV) {
        return full.split(' ').map(word).collect::<Vec<_>>().join(" ");
    }
    if let Some(r) = crate::loans::respell("hu", &lw) {
        return word(&r);
    }
    let c: Vec<char> = crate::chars::vec(&lw);
    // a lone letter is read by its name (s = és is a letter name too: ɛʃ)
    if c.len() == 1 {
        if let Some(name) = letter_name(c[0]) {
            return stress_first(name);
        }
    }
    let mut segs = letters_to_segs(&c);
    if segs.iter().all(|s| s.kind != Kind::Vowel) {
        // consonant-only token (abbreviation): spell it, primary stress on the last letter
        let names: Vec<&str> = c.iter().filter_map(|&ch| letter_name(ch)).collect();
        let mut out = String::new();
        for (k, name) in names.iter().enumerate() {
            let s = stress_first(name);
            if k + 1 < names.len() {
                out.push_str(&s.replace('ˈ', "ˌ"));
            } else {
                out.push_str(&s);
            }
        }
        return out;
    }
    if SILENT_H.contains(&lw.as_str()) {
        segs.pop();
    }
    egy_long(&lw, &mut segs);
    assimilate(&mut segs);
    render(&segs)
}

fn letter_name(ch: char) -> Option<&'static str> {
    let table = LETTERS.unwrap();
    Some(match ch {
        'a'..='z' => table[(ch as u8 - b'a') as usize],
        'á' => "aː",
        'é' => "eː",
        'í' => "iː",
        'ó' => "oː",
        'ö' => "ø",
        'ő' => "øː",
        'ú' => "uː",
        'ü' => "y",
        'ű' => "yː",
        _ => return None,
    })
}

/// `ˈ` right before the first vowel of a phoneme string.
fn stress_first(name: &str) -> String {
    let pos = name.find(|ch: char| "ɑaɛeioøuy".contains(ch)).unwrap_or(0);
    format!("{}ˈ{}", &name[..pos], &name[pos..])
}

// ==== dev-only block: no second source, backed only by development words; empty the lists to take them out ====
/// cseh, éh: silent h before a consonant (éhség) and in Csehország.
const MUTE_H_DEV: &[&str] = &["cse", "é"];
/// Thaiföld with a long aː.
const THAI_DEV: &[&str] = &["thai"];
// ==== end of the dev-only block ====

/// Greedy longest-match of the Hungarian (multi)graphs.
fn letters_to_segs(c: &[char]) -> Vec<Seg> {
    let n = c.len();
    let at = |i: usize| -> char { if i < n { c[i] } else { '#' } };
    let mut segs: Vec<Seg> = Vec::with_capacity(n + 2);
    let mut i = 0usize;
    // (letters, phone, long)
    const MULTI: &[(&str, &str, bool)] = &[
        ("ddzs", "dʒ", true), ("dzs", "dʒ", false),
        ("ccs", "tʃ", true), ("cs", "tʃ", false),
        ("ssz", "s", true), ("szsz", "s", true), ("sz", "s", false),
        ("zzs", "ʒ", true), ("zszs", "ʒ", true), ("zs", "ʒ", false),
        ("ggy", "ɟ", true), ("gygy", "ɟ", true), ("gy", "ɟ", false),
        ("tty", "c", true), ("tyty", "c", true), ("ty", "c", false),
        ("nny", "ɲ", true), ("nyny", "ɲ", true), ("ny", "ɲ", false),
        ("lly", "j", true), ("lyly", "j", true), ("ly", "j", false),
        ("ddz", "dz", true), ("dzdz", "dz", true), ("dz", "dz", false),
        ("sch", "ʃ", false), ("ch", "h", false), ("cz", "ts", false), ("qu", "kv", false),
    ];
    while i < n {
        let ch = c[i];
        let mut hit = None;
        if matches!(ch, 'c' | 'd' | 'g' | 'l' | 'n' | 'q' | 's' | 't' | 'z') {
            for &(letters, ph, long) in MULTI {
                // the table is ASCII, so bytes compare with chars directly
                let lb = letters.as_bytes();
                if i + lb.len() <= n && lb.iter().zip(&c[i..]).all(|(&b, &x)| x == b as char) {
                    hit = Some((lb.len(), ph, long));
                    break;
                }
            }
        }
        // z + the suffix -ság/-ség (igazság, község) and z + sz (közszolgálat,
        // százszor) are not the digraph zs; c + sz (nyolcszor) is not cs
        if ch == 'z' && at(i + 1) == 's' && ((matches!(at(i + 2), 'á' | 'é') && at(i + 3) == 'g') || at(i + 2) == 'z') {
            hit = None;
        }
        if ch == 'c' && at(i + 1) == 's' && at(i + 2) == 'z' {
            hit = None;
        }
        // harminchat, lánchíd, tánchoz: c + h over the seam, not ch (rests on development words)
        if ch == 'c' && at(i + 1) == 'h' {
            let rest: String = c[i + 1..].iter().collect();
            if matches!(rest.as_str(), "hoz" | "hez" | "höz") && i > 1 && c[0] != 's' || i > 0 && c[i - 1] == 'n' && ["hat", "hét", "három", "hárm", "híd"].iter().any(|x| rest.starts_with(x)) {
                segs.push(seg("ts"));
                i += 1;
                continue;
            }
        }
        // the h of céh, düh, juh, méh, rüh may be silent before a consonant: méhtől [métől] (AkH. 12, point 74, https://helyesiras.mta.hu/helyesiras/default/akh12);
        // MUTE_H_DEV has the words that point does not name. th is t in old family names and German names, Csáth [csát], Werther [verter] (same rules, the lists of old letters and of foreign names)
        if ch == 'h' {
            let first: String = c[..i].iter().collect();
            let before_c = i + 1 < n && !"aáeéiíoóöőuúüűy".contains(at(i + 1));
            let mute = before_c && (["mé", "ju", "rü", "dü", "cé"].contains(&first.as_str()) || MUTE_H_DEV.contains(&first.as_str()))
                || MUTE_H_DEV.contains(&"cse") && first == "cse" && c[i + 1..].starts_with(&['o', 'r', 's', 'z', 'á', 'g'])
                || first == "t"
                || ["at", "hort", "bet", "lut", "mat", "kossut", "ort", "got"].contains(&first.as_str()) && !(first == "at" && at(i + 1) == 'a')
                    && ["athén", "horthy", "bethlen", "luther", "math", "kossuth", "ortho", "goth"].iter().any(|x| c.iter().collect::<String>().starts_with(x));
            if mute {
                i += 1;
                continue;
            }
        }
        // superlative leg- and ország- before gy: g + gy (leggyakoribb, országgyűlés)
        if ch == 'g' && at(i + 1) == 'g' && at(i + 2) == 'y' {
            let prefix: String = c[..=i].iter().collect();
            let rest: String = c[i + 3..].iter().collect();
            // meg- + gy-verb (meggyőz, meggyógyul), not the fruit meggy (meggyes, meggyet)
            let meg_verb = prefix == "meg" && rest.chars().count() >= 2 && !rest.starts_with('e');
            if prefix == "leg" || prefix.ends_with("ország") || meg_verb {
                segs.push(seg("ɡ"));
                i += 1;
                continue;
            }
        }
        if let Some((len, ph, long)) = hit {
            // ch: h in Greek/Latin loans (technika), tʃ at the start (chip) and at the end of names (Madách)
            let ph = if ph == "h" && len == 2 && ((i + 2 == n && i > 0) || i == 0) { "tʃ" } else { ph };
            if ph == "kv" {
                segs.push(seg("k"));
                segs.push(seg("v"));
            } else {
                let mut s = seg(ph);
                s.long = long;
                segs.push(s);
            }
            i += len;
            continue;
        }
        let ph: &'static str = match ch {
            'a' if i == 2 && THAI_DEV.iter().any(|x| c.iter().collect::<String>().starts_with(x)) => "aː",
            'a' => "ɑ",
            'á' => "aː",
            'e' => "ɛ",
            'é' => "eː",
            'i' | 'í' => if ch == 'i' { "i" } else { "iː" },
            'o' => "o",
            'ó' => "oː",
            'ö' => "ø",
            'ő' => "øː",
            'u' => "u",
            'ú' => "uː",
            'ü' => "y",
            'ű' => "yː",
            'b' => "b",
            'c' => "ts",
            'd' => "d",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'j' => "j",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'p' => "p",
            'q' => "k",
            'r' => "r",
            's' => "ʃ",
            't' => "t",
            'v' | 'w' => "v",
            'x' => {
                segs.push(seg("k"));
                segs.push(seg("s"));
                i += 1;
                continue;
            }
            'y' => if i == 0 && is_vowel_letter(at(1)) { "j" } else { "i" },
            'z' => "z",
            _ => {
                i += 1;
                continue;
            }
        };
        let mut s = seg(ph);
        // doubled consonant letter = long consonant
        if s.kind != Kind::Vowel && at(i + 1) == ch {
            s.long = true;
            i += 1;
        }
        segs.push(s);
        i += 1;
    }
    // dz and dzs are long between vowels and after a vowel at the end (edző, bodza, bridzs)
    // but for these (en.wikipedia and hu.wikipedia, Dzs): tinédzser, büdzsé, Fudzsi
    const SHORT_DZS: &[&str] = &["tinédzs", "büdzs", "fudzs", "fridzs", "gudzs", "gádzs", "dzsiudzs"];
    let w: String = c.iter().collect();
    let short = w.contains("dzs") && SHORT_DZS.iter().any(|s| w.contains(s));
    let m = segs.len();
    for i in 1..m {
        if !short && matches!(segs[i].ph, "dz" | "dʒ") && segs[i - 1].kind == Kind::Vowel && (i + 1 == m || segs[i + 1].kind == Kind::Vowel) {
            segs[i].long = true;
        }
    }
    segs
}

/// `egy` as a word or stem is `ɛɟː` (egy, egyik, egyet, együtt, huszonegy)
/// except in the derivatives listed in EGY_SHORT.
fn egy_long(lw: &str, segs: &mut [Seg]) {
    if let Some(stem) = lw.strip_suffix("egy") {
        if stem.is_empty() || EGY_PREFIX.iter().any(|p| stem.ends_with(p)) {
            if let Some(last) = segs.last_mut() {
                if last.ph == "ɟ" {
                    last.long = true;
                }
            }
        }
    }
    if let Some(p) = lw.find("egy") {
        let prefix = &lw[..p];
        let base = &lw[p..];
        let short = EGY_SHORT.iter().any(|s| if let Some(w) = s.strip_suffix('#') { base == w } else { base.starts_with(s) });
        if (prefix.is_empty() || EGY_PREFIX.contains(&prefix)) && base.chars().nth(3).map_or(false, is_vowel_letter) && !short {
            // the ɟ is the segment after the (k+1)-th vowel, k = vowels in the prefix
            let k = prefix.chars().filter(|&c| is_vowel_letter(c)).count();
            let idx = segs.iter().enumerate().filter(|(_, s)| s.kind == Kind::Vowel).nth(k).map(|(i, _)| i + 1);
            if let Some(s) = idx.and_then(|i| segs.get_mut(i)) {
                if s.ph == "ɟ" {
                    s.long = true;
                }
            }
        }
    }
    // millió and its forms have a short l (milliárd keeps the long one)
    if lw.starts_with("millió") {
        if let Some(s) = segs.iter_mut().find(|s| s.ph == "l") {
            s.long = false;
        }
    }
    // kisebb and its derivatives: long ʃ
    if lw.contains("kisebb") {
        if let Some(s) = segs.iter_mut().find(|s| s.ph == "ʃ") {
            s.long = true;
        }
    }
}

fn is_sib_fric(ph: &str) -> bool {
    matches!(ph, "s" | "z" | "ʃ" | "ʒ")
}

/// Consonant sandhi inside the word: j-assimilation, sibilant assimilation,
/// regressive voicing, identical-cluster merge and degemination.
fn assimilate(segs: &mut Vec<Seg>) {
    // n before p b is m (különböző, azonban)
    for i in 1..segs.len() {
        if segs[i - 1].ph == "n" && matches!(segs[i].ph, "p" | "b") {
            segs[i - 1].ph = "m";
        }
    }
    // j-assimilation: tj dj gyj tyj nyj nj lj
    let mut i = 0;
    while i + 1 < segs.len() {
        if segs[i + 1].ph == "j" && !segs[i + 1].long {
            let to = match segs[i].ph {
                "t" | "c" => Some("c"),
                "d" | "ɟ" => Some("ɟ"),
                "n" | "ɲ" => Some("ɲ"),
                "l" => Some("j"),
                _ => None,
            };
            if let Some(to) = to {
                let mut s = seg(to);
                s.long = true;
                segs[i] = s;
                segs.remove(i + 1);
                continue;
            }
        }
        i += 1;
    }
    // sibilant assimilation: t/d + s/sz/c/cs -> long affricate; sibilant fricative + sibilant fricative -> the second, long;
    // l + r -> rr (balra), n + m -> mm (önmaga)
    let mut i = 0;
    while i + 1 < segs.len() {
        let (a, b) = (segs[i].ph, segs[i + 1].ph);
        if (a == "l" && !segs[i].long && b == "r") || (a == "n" && b == "m") {
            let mut s = segs[i + 1];
            s.long = true;
            segs[i] = s;
            segs.remove(i + 1);
            continue;
        }
        if matches!(a, "t" | "d") && !segs[i].long {
            let to = match b {
                "ʃ" | "tʃ" => Some("tʃ"),
                "s" | "ts" => Some("ts"),
                "ʒ" | "dʒ" => Some("dʒ"),
                "z" | "dz" => Some("dz"),
                _ => None,
            };
            if let Some(to) = to {
                let mut s = seg(to);
                s.long = true;
                segs[i] = s;
                segs.remove(i + 1);
                continue;
            }
        }
        if is_sib_fric(a) && is_sib_fric(b) && !segs[i].long {
            let mut s = segs[i + 1];
            s.long = true;
            segs[i] = s;
            segs.remove(i + 1);
            continue;
        }
        i += 1;
    }
    // regressive voicing: an obstruent takes the voicing of the following obstruent;
    // v and h undergo but do not trigger (hatvan, adhat -> ɑthɑt)
    let n = segs.len();
    for i in (0..n.saturating_sub(1)).rev() {
        let next = segs[i + 1];
        let (Kind::Obs { .. }, Kind::Obs { voiced }) = (segs[i].kind, next.kind) else { continue };
        if next.ph == "v" {
            continue;
        }
        let cur = segs[i].ph;
        if cur == "h" {
            continue;
        }
        let to = if voiced { voiced_of(cur) } else { voiceless_of(cur) };
        if !to.is_empty() && to != cur {
            segs[i].ph = to;
            segs[i].kind = Kind::Obs { voiced };
        }
    }
    // identical adjacent consonants merge into a long one (tudtam -> tutːɑm)
    let mut i = 0;
    while i + 1 < segs.len() {
        if segs[i].kind != Kind::Vowel && segs[i].ph == segs[i + 1].ph {
            segs[i].long = true;
            segs.remove(i + 1);
            continue;
        }
        i += 1;
    }
    // degemination: a long consonant next to another consonant is short (hallgat, jobbra, mondd)
    let n = segs.len();
    for i in 0..n {
        if !segs[i].long || segs[i].kind == Kind::Vowel {
            continue;
        }
        let before = i > 0 && segs[i - 1].kind != Kind::Vowel;
        let after = i + 1 < n && segs[i + 1].kind != Kind::Vowel;
        if before || after {
            segs[i].long = false;
        }
    }
}

fn render(segs: &[Seg]) -> String {
    let mut out = String::with_capacity(segs.len() * 3 + 2);
    let mut stressed = false;
    for s in segs {
        if s.kind == Kind::Vowel && !stressed {
            out.push('ˈ');
            stressed = true;
        }
        out.push_str(s.ph);
        if s.long {
            // espeak: stops, affricates and palatals with ː, fricatives and sonorants doubled
            if matches!(s.ph, "p" | "b" | "t" | "d" | "k" | "ɡ" | "ts" | "dz" | "tʃ" | "dʒ" | "c" | "ɟ") {
                out.push('ː');
            } else {
                out.push_str(s.ph);
            }
        }
    }
    out
}

/// Final obstruents of `ph` take the voicing of the obstruent that begins the next word; v does not trigger it, h does
/// not undergo it.
fn voice_final(ph: &mut String, next: &str) {
    const OBS: &[&str] = &["dʒ", "dz", "tʃ", "ts", "p", "t", "k", "f", "s", "ʃ", "c", "b", "d", "ɡ", "v", "z", "ʒ", "ɟ"];
    let next = next.trim_start_matches(['ˈ', 'ˌ']);
    let voiced = match OBS.iter().find(|o| next.starts_with(**o)) {
        Some(&"v") => return,
        Some(o) => voiceless_of(o) != *o,
        None if next.starts_with('h') => false,
        None => return,
    };
    let mut tail = String::new();
    loop {
        let long = ph.ends_with('ː');
        let body = ph.strip_suffix('ː').unwrap_or(ph);
        let Some(o) = OBS.iter().find(|o| body.ends_with(**o)) else { break };
        let to = if voiced { voiced_of(o) } else { voiceless_of(o) };
        tail = format!("{to}{}{tail}", if long { "ː" } else { "" });
        ph.truncate(body.len() - o.len());
    }
    ph.push_str(&tail);
}

/// Case suffixes written with a hyphen after a number or an acronym (1848-ban,
/// 25-től, BKV-nál); the tokenizer hands them over as separate words.
const SUFFIXES: &[&str] = &[
    "ban", "ben", "ba", "be", "ból", "ből", "nak", "nek", "ra", "re", "ról", "ről", "tól", "től", "hoz", "hez",
    "höz", "ig", "an", "on", "en", "ön", "án", "én", "at", "et", "ot", "öt", "val", "vel", "as", "es", "os", "ös", "ás",
    "és", "ig", "kor", "nál", "nél", "ként", "szor", "szer", "ször", "tel", "mal", "mel", "gyel", "ttel", "ssal",
    "ssel", "cal", "cel", "ikén", "ike", "iki", "ei", "ai", "i", "ét", "át", "ért", "ik", "edik", "adik", "odik",
    "ödik", "es", "ös", "os", "as", "ának", "ének", "ára", "ére", "ában", "ében", "ából", "éből",
];

/// Sentence pass: a hyphenated suffix after a number or acronym is glued to it
/// without its own stress (espeak: `nɛɟvɛnɲoltsbˌɑn`). Between two words without a
/// pause only the voicing of obstruents carries over, as inside a word (hat gép
/// `hɑd ɡeːp`, víz kell `viːs kɛll`; general knowledge of the language, no gold scores it); espeak leaves
/// every word alone.
pub fn join(outs: &mut [Out]) {
    const NUMBER_ENDS: &[&str] = &[
        "egy", "kettő", "három", "négy", "öt", "hat", "hét", "nyolc", "kilenc", "tíz", "húsz", "harminc", "negyven",
        "ötven", "hatvan", "hetven", "nyolcvan", "kilencven", "száz", "ezer", "millió", "milliárd", "nulla",
    ];
    // the articles a/az are proclitic: no stress of their own before their noun phrase (Siptár & Törkenczy, The
    // Phonology of Hungarian: the article is a clitic; en.wiktionary az/egy list only the isolated, stressed form).
    // Standing alone (before punctuation) they keep it. `egy` and the demonstrative `az a` are not decided by the next
    // word any more: `egy` keeps its dictionary stress, `az` is always the article.
    for k in 0..outs.len().saturating_sub(1) {
        if matches!(outs[k].src.as_str(), "a" | "az") && !outs[k].pause_after && !outs[k + 1].ph.is_empty() {
            outs[k].ph = outs[k].ph.replace('ˈ', "");
        }
    }
    for k in 1..outs.len() {
        let (a, b) = outs.split_at_mut(k);
        let prev = &mut a[k - 1];
        let cur = &mut b[0];
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() || !SUFFIXES.contains(&cur.src.as_str()) {
            continue;
        }
        // only after a number word or a consonant-only acronym (BKV)
        let number = NUMBER_ENDS.iter().any(|n| prev.src.ends_with(n));
        let acronym = !prev.src.chars().any(is_vowel_letter) && prev.src.chars().all(|c| crate::chars::letter(c));
        if !number && !acronym {
            continue;
        }
        let tail: String = cur.ph.chars().filter(|&c| c != 'ˈ' && c != 'ˌ').collect();
        prev.ph.push_str(&tail);
        prev.punct = std::mem::take(&mut cur.punct);
        prev.pause_after = cur.pause_after;
        cur.ph.clear();
    }
    // from the right, so that a change is seen by the word before (rest hat gép)
    let filled: Vec<usize> = (0..outs.len()).filter(|&k| !outs[k].ph.is_empty()).collect();
    for w in filled.windows(2).rev() {
        if !outs[w[0]].pause_after && outs[w[0]].punct.is_empty() {
            let next = outs[w[1]].ph.clone();
            voice_final(&mut outs[w[0]].ph, &next);
        }
    }
}

const ONES: [&str; 10] = ["nulla", "egy", "kettő", "három", "négy", "öt", "hat", "hét", "nyolc", "kilenc"];
/// Forms used inside compounds (kétszáz, kétezer, kétmillió).
const ONES_C: [&str; 10] = ["", "egy", "két", "három", "négy", "öt", "hat", "hét", "nyolc", "kilenc"];
const TENS: [&str; 10] = ["", "tíz", "húsz", "harminc", "negyven", "ötven", "hatvan", "hetven", "nyolcvan", "kilencven"];
const TEENS: [&str; 10] = ["tizen", "huszon", "harminc", "negyven", "ötven", "hatvan", "hetven", "nyolcvan", "kilencven", ""];

/// `last`: the final group of the number, where 2 is "kettő" (tizenkettő)
/// instead of the compound form "két" (tizenkétezer).
fn below_1000(n: u128, last: bool) -> String {
    let mut s = String::new();
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    let one = |d: usize| if d == 2 && last { "kettő" } else { ONES_C[d] };
    if h > 0 {
        if h > 1 {
            s.push_str(ONES_C[h]);
        }
        s.push_str("száz");
    }
    if r >= 10 {
        if r % 10 == 0 {
            s.push_str(TENS[r / 10]);
        } else {
            s.push_str(TEENS[r / 10 - 1]);
            s.push_str(one(r % 10));
        }
    } else if r > 0 {
        s.push_str(one(r));
    }
    s
}

/// Cardinal number words. Up to 2000 one word (ezernyolcszáznegyvennyolc);
/// above, the thousand-groups are hyphenated (kétezer-huszonnégy), and `word`
/// stresses each part.
/// Ordinal `N.` before a lower-case word, 1-99 (hu.wiktionary ötödik: első, második, harmadik, ...).
/// Compounds take the combining unit form (tizenegyedik, huszonkettedik).
pub fn ordinal(n: u128) -> Option<Vec<String>> {
    const ALONE: [&str; 10] = ["", "első", "második", "harmadik", "negyedik", "ötödik", "hatodik", "hetedik", "nyolcadik", "kilencedik"];
    const UNIT: [&str; 10] = ["", "egyedik", "kettedik", "harmadik", "negyedik", "ötödik", "hatodik", "hetedik", "nyolcadik", "kilencedik"];
    const TEN_OR: [&str; 10] = ["", "tizedik", "huszadik", "harmincadik", "negyvenedik", "ötvenedik", "hatvanadik", "hetvenedik", "nyolcvanadik", "kilencvenedik"];
    const TEN_PRE: [&str; 10] = ["", "tizen", "huszon", "harminc", "negyven", "ötven", "hatvan", "hetven", "nyolcvan", "kilencven"];
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    let w = match (n, t, u) {
        (1..=9, _, _) => ALONE[u].to_string(),
        (10..=99, _, 0) => TEN_OR[t].to_string(),
        (10..=99, _, _) => format!("{}{}", TEN_PRE[t], UNIT[u]),
        _ => return None,
    };
    Some(vec![w])
}

/// A number written in digits directly before a noun ends in `két`, not `kettő` (`2 alma` -> két alma, `12 ember` ->
/// tizenkét ember). Before a conjunction, a postposition, a verb or a particle the number stands alone and keeps
/// `kettő` (`2 és 3`, `2 vagy 3`, `2 volt`).
pub fn before_noun(words: &mut [String], next: &str) {
    const ALONE: &[&str] = &[
        "és", "s", "meg", "vagy", "illetve", "valamint", "de", "hogy", "mint", "is", "sem", "nem", "se", "a", "az", "van", "volt", "lesz", "lett", "vannak", "voltak",
        "után", "előtt", "között", "közül", "óta", "helyett", "mellett", "felé", "körül", "alatt", "fölött", "felett", "szerint", "miatt", "nélkül", "ellen", "pedig", "már", "még",
        "csak", "akkor", "ha", "akár", "plusz", "mínusz", "per", "egész", "kerül", "jön", "jött", "maradt", "marad", "kell", "elég", "ért",
    ];
    let lower = next.to_lowercase();
    // a case ending written after the digits (`1492-ben`, `2-es`) joins the full form: kilencvenkettőben
    if ALONE.contains(&lower.as_str()) || SUFFIXES.contains(&lower.as_str()) || !next.chars().all(|c| crate::chars::letter(c) || c == '-') || next.chars().count() < 2 {
        return;
    }
    if let Some(last) = words.last_mut() {
        if let Some(stem) = last.strip_suffix("kettő") {
            *last = format!("{stem}két");
        }
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["nulla".into()];
    }
    if n < 10 {
        return vec![ONES[n as usize].into()];
    }
    const SCALES: [&str; 6] = ["ezer", "millió", "milliárd", "billió", "billiárd", "trillió"];
    let mut groups: Vec<u128> = Vec::new();
    let mut m = n;
    while m > 0 {
        groups.push(m % 1000);
        m /= 1000;
    }
    let mut parts: Vec<String> = Vec::new();
    for (gi, &g) in groups.iter().enumerate().rev() {
        if g == 0 {
            continue;
        }
        let mut p = String::new();
        if gi == 0 {
            p.push_str(&below_1000(g, true));
        } else {
            let scale = SCALES.get(gi - 1).copied().unwrap_or("trillió");
            // "ezer" alone for 1000; the others take "egy"
            if !(g == 1 && gi == 1) {
                p.push_str(&below_1000(g, false));
            }
            p.push_str(scale);
        }
        parts.push(p);
    }
    if n <= 2000 {
        vec![parts.concat()]
    } else {
        parts
    }
}

/// `n` times: kétszer, háromszor, ötször (the suffix follows the vowels of the last number word).
pub(crate) fn times(n: u128) -> String {
    let w = cardinal(n).join(" ");
    let w = w.strip_suffix("kettő").map_or(w.clone(), |h| format!("{h}két"));
    let end = if w.ends_with("öt") { "ször" } else if w.ends_with(|c| c == 'ó') || w.chars().rev().find(|c| "aáoóuúeéiíöőüű".contains(*c)).is_some_and(|c| "aáoóuú".contains(c)) || w.ends_with("harminc") { "szor" } else { "szer" };
    format!("{w}{end}")
}

/// With `n` (-val, -vel, which take on the last consonant): hárommal, kettővel, tízzel.
pub(crate) fn with(n: u128) -> String {
    let w = cardinal(n).join(" ");
    let back = !w.ends_with("egy") && w.ends_with("harminc") || w.chars().rev().find(|c| "aáoóuúeéiíöőüű".contains(*c)).is_some_and(|c| "aáoóuú".contains(c));
    let (stem, v) = match w.chars().last() {
        Some('a') => (format!("{}á", &w[..w.len() - 1]), "v".to_string()),
        Some(c) if "ióőúűé".contains(c) => (w.clone(), "v".into()),
        // egy: eggyel, négy: néggyel, húsz: hússzal
        _ if w.ends_with("gy") => (w[..w.len() - 1].to_string(), "gy".into()),
        _ if w.ends_with("sz") => (w[..w.len() - 1].to_string(), "sz".into()),
        Some(c) => (w.clone(), c.to_string()),
        None => return w,
    };
    format!("{stem}{v}{}", if back { "al" } else { "el" })
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "százalék",
        '$' => "dollár",
        '€' => "euró",
        '£' => "font",
        '&' => "és",
        '+' => "plusz",
        '@' => "kukac",
        '°' => "fok",
        '=' => "egyenlő",
        _ => return None,
    })
}

#[cfg(test)]
crate::memo::agree!(
    paired[&'static str](ABBREV),
);

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    /// Voicing across the word boundary.
    #[test]
    fn voicing_between_words() {
        let say = |t: &str| {
            let mut o: Vec<crate::Out> = t.split(' ').map(|w| crate::Out { ph: super::word(w), punct: String::new(), pause_after: false, src: w.into(), cap: false }).collect();
            super::join(&mut o);
            o.iter().map(|o| o.ph.clone()).collect::<Vec<_>>().join(" ")
        };
        for (t, p) in [
            ("hat gép", "hˈɑd ɡˈeːp"), ("víz kell", "vˈiːs kˈɛll"), ("húsz bab", "hˈuːz bˈɑb"), ("rossz ház", "rˈoss hˈaːz"), ("kalap van", "kˈɑlɑp vˈɑn"), ("nagy ház", "nˈɑc hˈaːz"),
            ("ezt be", "ˈɛzd bˈɛ"), ("nyolc zebra", "ɲˈoldz zˈɛbrɑ"), ("szép ember", "sˈeːp ˈɛmbɛr"),
        ] {
            assert_eq!(say(t), p, "{t}");
        }
    }

    #[test]
    fn basics() {
        for (w, p) in [
            // vowels and stress
            ("nem", "nˈɛm"),
            ("az", "ˈɑz"),
            ("három", "hˈaːrom"),
            ("első", "ˈɛlʃøː"),
            ("ürügy", "ˈyryɟ"),
            ("bringa", "brˈinɡɑ"),
            ("miért", "mˈieːrt"),
            ("hosszú", "hˈossuː"),
            ("tűz", "tˈyːz"),
            // digraphs and their doubled forms
            ("szép", "sˈeːp"),
            ("zsák", "ʒˈaːk"),
            ("csak", "tʃˈɑk"),
            ("dzsungel", "dʒˈunɡɛl"),
            ("magyar", "mˈɑɟɑr"),
            ("kutya", "kˈucɑ"),
            ("nyár", "ɲˈaːr"),
            ("lyuk", "jˈuk"),
            ("meggy", "mˈɛɟː"),
            ("hattyú", "hˈɑcːuː"),
            ("könnyű", "kˈøɲɲyː"),
            ("friss", "frˈiʃʃ"),
            ("öccs", "ˈøtʃː"),
            ("vicces", "vˈitsːɛʃ"),
            ("edző", "ˈɛdzːøː"),
            ("egészség", "ˈɛɡeːʃʃeːɡ"),
            ("kettő", "kˈɛtːøː"),
            ("ellen", "ˈɛllɛn"),
            ("taxi", "tˈɑksi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn sandhi() {
        for (w, p) in [
            // j-assimilation
            ("tudja", "tˈuɟːɑ"),
            ("látja", "lˈaːcːɑ"),
            ("anyja", "ˈɑɲɲɑ"),
            ("bánja", "bˈaːɲɲɑ"),
            ("teljes", "tˈɛjjɛʃ"),
            ("hallja", "hˈɑjjɑ"),
            ("hagyj", "hˈɑɟː"),
            ("mondja", "mˈonɟɑ"),
            // sibilants
            ("tanítson", "tˈɑniːtʃːon"),
            ("szabadság", "sˈɑbɑtʃːaːɡ"),
            ("kétszer", "kˈeːtsːɛr"),
            ("igazság", "ˈiɡɑʃʃaːɡ"),
            ("község", "kˈøʃʃeːɡ"),
            // voicing
            ("azt", "ˈɑst"),
            ("népdal", "nˈeːbdɑl"),
            ("rakd", "rˈɑɡd"),
            ("szívtelen", "sˈiːftɛlɛn"),
            ("hatvan", "hˈɑtvɑn"),
            ("adhat", "ˈɑthɑt"),
            ("egyszer", "ˈɛcsɛr"),
            ("nagyság", "nˈɑcʃaːɡ"),
            ("tudtam", "tˈutːɑm"),
            ("kezdte", "kˈɛstɛ"),
            // degemination, egy-, silent h
            ("hallgat", "hˈɑlɡɑt"),
            ("jobbra", "jˈobrɑ"),
            ("egyik", "ˈɛɟːik"),
            ("egy", "ˈɛɟː"),
            ("huszonegy", "hˈusonɛɟː"),
            ("egyedül", "ˈɛɟɛdyl"),
            ("egyértelmű", "ˈɛɟːeːrtɛlmyː"),
            ("tizenegyedik", "tˈizɛnɛɟːɛdik"),
            ("méh", "mˈeː"),
            ("méhek", "mˈeːhɛk"),
            ("kossuth", "kˈoʃut"),
            ("s", "ˈɛʃʃ"),
            ("mintha", "mˈinthɑ"),
            ("balra", "bˈɑrrɑ"),
            ("közszolgálat", "kˈøssolɡaːlɑt"),
            ("leggyakoribb", "lˈɛɡɟɑkoribː"),
            ("megy", "mˈɛɟ"),
            ("mindegyik", "mˈindɛɟːik"),
            ("megegyezik", "mˈɛɡɛɟːɛzik"),
            ("meggyőz", "mˈɛɡɟøːz"),
            ("meggyes", "mˈɛɟːɛʃ"),
            ("legkisebb", "lˈɛkːiʃʃɛbː"),
            ("önmaga", "ˈømmɑɡɑ"),
            ("db", "dˈɑrɑb"),
            ("cs", "tʃˈeː"),
            ("kétezer-huszonnégy", "kˈeːtɛzɛr hˈusonneːɟ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn suffix_join() {
        use crate::Out;
        let mk = |src: &str| Out { ph: word(src), punct: String::new(), pause_after: false, src: src.to_string(), cap: false };
        let mut outs = vec![mk("ezernyolcszáznegyvennyolc"), mk("ban"), mk("és"), mk("ma"), mk("tóth"), mk("és"), mk("bkv"), mk("nál")];
        super::join(&mut outs);
        let got: Vec<&str> = outs.iter().map(|o| o.ph.as_str()).collect();
        assert_eq!(got, ["ˈɛzɛrɲoltssaːznɛɟvɛɲɲoltsbɑn", "", "ˈeːʃ", "mˈɑ", "tˈoːt", "ˈeːʒ", "bˌeːkˌaːvˈeːnaːl", ""]);
    }

    #[test]
    fn numbers() {
        assert_eq!(cardinal(0), vec!["nulla"]);
        assert_eq!(cardinal(2), vec!["kettő"]);
        assert_eq!(cardinal(25), vec!["huszonöt"]);
        assert_eq!(cardinal(200), vec!["kétszáz"]);
        assert_eq!(cardinal(1000), vec!["ezer"]);
        assert_eq!(cardinal(1848), vec!["ezernyolcszáznegyvennyolc"]);
        assert_eq!(cardinal(2000), vec!["kétezer"]);
        assert_eq!(cardinal(2024), vec!["kétezer", "huszonnégy"]);
        assert_eq!(cardinal(1_000_000), vec!["egymillió"]);
        assert_eq!(cardinal(3_500_012), vec!["hárommillió", "ötszázezer", "tizenkettő"]);
    }
}
