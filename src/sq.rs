//! Albanian grapheme-to-phoneme: Latin script to IPA. Rules only, no lexicon.
//!
//! The orthography is phonemic: digraphs `dh gj ll nj rr sh th xh zh`, `q` and `gj` palatal, `ë` schwa,
//! `ç` `tʃ`, `c` `ts`, `x` `dz`. Notation follows espeak-ng's `sq` voice: `ð`, `θ`, and the palatals
//! `q` `tɕ`, `gj` `dʑ` (the Wiktionary data has `c ɟ`), `ɛ` for e, `ɔ` for o, dark `ɫ` for `ll`,
//! `ɾ` for r and `r` for `rr` (espeak writes `r` for both; the flap is kept apart here), `ʌ` for a stressed ë and `ə` otherwise.
//!
//! Stress stays on the last syllable of the stem (Newmark, Hubbard & Prifti 1982; Trommer & Grimm 2004): a final
//! closed syllable is stressed, a final vowel and the inflectional endings are not, a syllable in ë never is unless the
//! word has no other vowel. Three short lists hold the words that depart from this. `ˌ` stands on every odd syllable at
//! least two before the stressed one.
//!
//! Not modelled: other lexical exceptions, the allophones of `e` (ɛ/e), `a` (a/ɑ), vowel length.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "presje";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "tse", "de", "e", "fe", "ɡe", "he", "i", "je", "ke", "le", "me", "ne", "o", "pe", "ce", "re", "se", "te", "u", "ve", "dublve", "iks", "y", "ze",
]);

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'ë' | 'i' | 'o' | 'u' | 'y')
}

/// Short adverbs, pronouns and Turkish or Romance nouns whose last vowel is stressed against the rules below.
const FINAL_WORDS: &[&str] = &[
    "ashtu", "kështu", "gjithashtu", "këtu", "aty", "atje", "tani", "diku", "asgjë", "gjithçka", "diçka", "dica", "ai", "ajo", "ata", "ato", "atë", "këta", "këto", "këtë", "asnjë", "ndonjë", "sepse", "përse", "apo", "sapo", "pasi", "derisa", "ndërsa",
    "madje", "tashmë", "kudo", "gjithsesi", "njeri", "asnjeri", "shtëpi", "vërtet", "kujdes", "qytet", "kafe", "vëlla", "budalla", "kala", "para", "sevda",
    "hata", "hava", "mëdha", "atdhe", "allme", "hale", "kacadre", "thikare", "dhëndër", "shëndet", "tërmet", "vullnet", "muhabet", "planet", "poet", "portret", "buxhet", "sekret", "njëzet", "dyzet",
    "internet", "skelet", "kabinet", "komitet", "ryshfet", "shtet", "rabat", "sahat", "kanat", "zanat", "shahin", "qefin", "jasemin", "kufi", "histori", "teori", "industri", "gjeometri",
    "akademi", "ekonomi", "filozofi", "geografi", "fotografi", "biografi", "demokraci", "polici", "energji", "bashki", "liri", "rini", "fuqi", "veti", "bari", "raki",
    "shqipëri", "gjermani", "poloni", "rumani", "maqedoni", "greqi", "turqi", "rusi", "angli", "itali", "serbi", "kroaci", "hungari", "bullgari", "austri", "suedi",
    "skoci", "britani", "japoni", "indi", "siri", "algjeri", "australi", "bosni", "magazinier", "inxhinier", "kredit", "vizit", "profit", "minut", "institut", "absolut", "tavut", "statut", "flamur",
    "bilur", "vesves", "çudi", "tashti", "imi", "arti", "llahtari", "kunat", "bollgur", "ahur", "qivur",
];

/// Words stressed on the first syllable (three or more syllables; the rules would give a later one).
const INITIAL_WORDS: &[&str] = &["djathtas", "majtas", "ejani", "radio", "video", "studio"];

/// Nouns in an unstressed -o; the imperatives and every other word in -o are stressed on it (dëgjo, harro, shiko).
const PENULT_O: &[&str] = &["foto", "piano", "banjo", "zero", "kilo", "euro", "metro", "disko", "kazino", "auto", "tango", "gjeto", "gorro", "moto", "embargo", "dhrongo", "fjongo", "cingo", "bakalaro", "xhiro"];

/// Index of the stressed vowel letter among the vowel letters of the word.
///
/// Albanian stress falls on the last syllable of the stem: a closed final syllable with a full vowel is stressed,
/// an open one (the case, number and person endings `-a -e -i -u -ë`) and every syllable in `ë` is not, and the
/// inflectional endings `-et -at -it -in -ut -un -es -esh -ur` keep the stress of the stem (Newmark, Hubbard & Prifti
/// 1982; Trommer & Grimm 2004). The groups `ua ue ye ie` before the end of the word are stressed on their first vowel.
fn stress_index(lw: &str, v: &[(usize, char)], s: &[char]) -> usize {
    let n = v.len();
    if n <= 1 {
        return 0;
    }
    // a listed word, alone or as the last part of a compound (kryeqytet)
    if FINAL_WORDS.iter().any(|w| lw == *w || w.len() >= 6 && lw.ends_with(w)) {
        return n - 1;
    }
    if INITIAL_WORDS.contains(&lw) {
        return 0;
    }
    if matches!(lw, "megjithatë" | "megjithëse") {
        return 1;
    }
    let ends = |e: &[&str]| e.iter().any(|x| lw.ends_with(x));
    let open = v[n - 1].0 + 1 == s.len();
    let last = v[n - 1].1;
    // ua ue ye ie: two vowel letters side by side, the first stressed (shkruaj, mësues, kryej, miell, punësuar)
    let group = |k: usize| k + 1 < n && v[k].0 + 1 == v[k + 1].0 && matches!((v[k].1, v[k + 1].1), ('u', 'a') | ('u', 'e') | ('y', 'e'));
    if group(n - 2) {
        return n - 2;
    }
    if lw.ends_with("iell") || lw.ends_with("iej") || matches!(lw, "fier" | "dielli" | "qielli" | "miell" | "miellit" | "qiellit" | "diellit") {
        return v.iter().position(|x| x.1 == 'i').unwrap_or(n - 2);
    }
    // the same group with one more ending after it: mësuesi, mësuese, punësuara, kuptueshëm, lyerës
    let ending = open && (last != 'o' || PENULT_O.contains(&lw))
        || last == 'ë'
        || lw.ends_with("em") && !ends(&["stem", "blem", "trem", "krem"])
        || lw.ends_with("ull") && lw != "grehull"
        || ends(&["it", "et", "in", "at", "ut", "un", "es", "esh", "ur", "ës", "ën", "ët"]) && !ends(&["itet"])
        || matches!(lw, "ikim" | "shohim" | "ishim" | "kishim" | "flasim" | "marrim" | "vijim" | "donim" | "shkonim" | "mundim" | "vinim" | "bënim");
    if !ending {
        return n - 1;
    }
    // stems whose own last syllable is closed and stressed although it looks like an ending
    let full_stem = ends(&[
        "itet", "gres", "teres", "roces", "adres", "spres", "teresit", "idat", "omat", "okat", "arat", "ultat", "ikat", "ndat", "rmat", "ivat", "irat", "ldat", "krat", "strat", "buzëqesh",
    ]);
    if full_stem {
        return n - 1;
    }
    if open && last == 'i' {
        // abstract nouns and the Turkish and Greek suffixes: -(ë)ri -(ë)si -xhi -çi -gji -logji -grafi -zofi -kraci -uri -eri
        let agent = lw.ends_with("uesi") || lw.ends_with("nxënësi") || lw.ends_with("dhënësi");
        if !agent && n >= 3 && ends(&["ëri", "ësi", "xhi", "çi", "ogji", "rgji", "grafi", "zofi", "kraci", "uri", "eri", "gori", "nomi", "atri", "isi", "tësi"]) && !lw.ends_with("imeri") {
            return n - 1;
        }
    }
    let mut k = n - 2;
    if n >= 3 {
        if group(n - 3) {
            return n - 3;
        }
        // an unstressable syllable before the ending: the stress is one further left (vajzëza, copëra, cilëve, zemrave, popullit)
        let case_ve = ends(&["ave", "eve", "ëve", "avet", "evet", "ëvet"]);
        let weak = v[k].1 == 'ë'
            || case_ve
            || ends(&["ulli", "ullit", "ullin", "azi", "ie", "ies", "ien"])
            || lw.ends_with("ura") && !ends(&["tura", "gura", "sura", "dura"]);
        if weak && (v[k - 1].1 != 'ë' || ends(&["ëse", "ëses", "ësen"])) {
            k -= 1;
            if n >= 4 && group(k - 1) {
                k -= 1;
            }
        }
    }
    k
}

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().collect();
    // (phoneme, is a vowel nucleus, is ë)
    let mut ph: Vec<(String, bool, bool)> = vec![];
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let two: Option<&str> = match (c, s.get(i + 1)) {
            ('d', Some('h')) => Some("ð"),
            ('g', Some('j')) => Some("dʑ"),
            ('l', Some('l')) => Some("ɫ"),
            ('n', Some('j')) => Some("ɲ"),
            ('r', Some('r')) => Some("r"),
            ('s', Some('h')) => Some("ʃ"),
            ('t', Some('h')) => Some("θ"),
            ('x', Some('h')) => Some("dʒ"),
            ('z', Some('h')) => Some("ʒ"),
            _ => None,
        };
        if let Some(p) = two {
            ph.push((p.into(), false, false));
            i += 2;
            continue;
        }
        let v = is_vowel_letter(c);
        let p = match c {
            'a' => "a",
            'b' => "b",
            'c' => "ts",
            'ç' => "tʃ",
            'd' => "d",
            'e' => "ɛ",
            'ë' => "ə",
            'f' => "f",
            'g' => "ɡ",
            'h' => "h",
            'i' => "i",
            'j' => "j",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'o' => "ɔ",
            'p' => "p",
            'q' => "tɕ",
            'r' => "ɾ",
            's' => "s",
            't' => "t",
            'u' => "u",
            'v' => "v",
            'x' => "dz",
            'y' => "y",
            'z' => "z",
            'w' => "v",
            _ => "",
        };
        if !p.is_empty() {
            ph.push((p.into(), v, c == 'ë'));
        }
        i += 1;
    }
    let letters: Vec<(usize, char)> = s.iter().enumerate().filter(|(_, c)| is_vowel_letter(**c)).map(|(i, c)| (i, *c)).collect();
    let prim = stress_index(lw, &letters, &s);
    // `ˌ` on odd syllables (1st, 3rd, ...) at least two before the stressed one
    let mut out = String::new();
    let mut syl = 0;
    for (p, v, e) in ph.iter() {
        if *v {
            if syl == prim {
                out.push('ˈ');
            } else if syl % 2 == 0 && syl + 2 <= prim {
                out.push('ˌ');
            }
            syl += 1;
            if *e && syl - 1 == prim {
                out.push('ʌ');
                continue;
            }
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["zero", "një", "dy", "tre", "katër", "pesë", "gjashtë", "shtatë", "tetë", "nëntë"];

fn below_100(n: u128) -> Vec<String> {
    let (t, u) = (n / 10, (n % 10) as usize);
    let mut v: Vec<String> = vec![];
    match t {
        0 => v.push(ONES[u].into()),
        1 => {
            v.push(if u == 0 {
                "dhjetë".into()
            } else if u == 1 {
                "njëmbëdhjetë".into()
            } else if u == 2 {
                "dymbëdhjetë".into()
            } else if u == 3 {
                "trembëdhjetë".into()
            } else {
                format!("{}mbëdhjetë", ONES[u])
            });
        }
        2 | 4 => {
            v.push(if t == 2 { "njëzet".into() } else { "dyzet".into() });
            if u > 0 {
                v.push("e".into());
                v.push(ONES[u].into());
            }
        }
        t => {
            // thirty is tridhjetë (tri-, not tre-)
            v.push(if t == 3 { "tridhjetë".into() } else { format!("{}dhjetë", ONES[t as usize]) });
            if u > 0 {
                v.push("e".into());
                v.push(ONES[u].into());
            }
        }
    }
    v
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(format!("{}qind", if h == 1 { "një" } else { ONES[h] }));
    }
    if r > 0 {
        if h > 0 {
            out.push("e".into());
        }
        out.extend(below_100(r));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["zero".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "miliard"), ((n / 1_000_000) % 1000, "milion"), ((n / 1000) % 1000, "mijë")] {
        if v > 0 {
            if v == 1 {
                out.push("një".into());
                out.push(name.into());
            } else {
                below_1000(v, &mut out);
                // dy milionë, tre miliardë (mijë does not change)
                out.push(if name == "mijë" { name.into() } else { format!("{name}ë") });
            }
        }
    }
    if n % 1000 > 0 {
        if n >= 1000 {
            out.push("e".into());
        }
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "përqind",
        '$' => "dollar",
        '€' => "euro",
        '£' => "paund",
        '&' => "dhe",
        '+' => "plus",
        '@' => "et",
        '°' => "gradë",
        '=' => "baraz",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("shqip", "ʃtɕˈip"),
            ("faleminderit", "fˌalɛmindˈɛɾit"),
            ("gjuha", "dʑˈuha"),
            ("çfarë", "tʃfˈaɾə"),
            ("zemër", "zˈɛməɾ"),
            ("dhe", "ðˈɛ"),
            ("shtëpi", "ʃtəpˈi"),
            ("xhami", "dʒˈami"),
            ("rrugë", "rˈuɡə"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    /// Stress on the last stem syllable: closed full final syllables, never the inflectional endings or ë.
    #[test]
    fn stress_of_the_stem() {
        for (w, p) in [
            ("kungoj", "kunɡˈɔj"),
            ("absolut", "ˌabsɔlˈut"),
            ("studentit", "studˈɛntit"),
            ("gazetave", "ɡazˈɛtavɛ"),
            ("mësuesi", "məsˈuɛsi"),
            ("punësuar", "pˌunəsˈuaɾ"),
            ("bukuri", "bˌukuɾˈi"),
            ("kategori", "kˌatɛɡɔɾˈi"),
            ("popull", "pˈɔpuɫ"),
            ("dëgjo", "dədʑˈɔ"),
            ("radio", "ɾˈadiɔ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "zero"), (10, "dhjetë"), (21, "njëzet e një"), (30, "tridhjetë"), (33, "tridhjetë e tre"), (100, "njëqind"), (101, "njëqind e një"), (1000, "një mijë"), (2024, "dy mijë e njëzet e katër")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
