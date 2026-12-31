//! Latvian grapheme-to-phoneme rules, notation shared with `pl.rs` / `ru.rs` (palatals as one phone).
//!
//! Rules (Wikipedia, "Latvian phonology", and the Wiktionary Latvian pronunciation appendix,
//! both CC BY-SA, read 2026-11-28):
//! * stress is on the first syllable of a word, in some compounds and adverbs on the second (`second_stress`; the pitch accent is not marked: tier A);
//! * `ā ē ī ū` are long (`ː`), `ie` is a diphthong, native `o` is `uo` (loans keep `o`, `loan_shape`, `et_loan`);
//! * `e ē` are open `æ` before a back vowel in the next syllable, otherwise closed `ɛ`; the
//!   quality is lexical in the language, this rule is a stand-in without a lexicon (`broad`: common nominatives with `æ`);
//! * `ķ ģ ļ ņ` are the palatals `c ɟ ʎ ɲ`; `c č dz dž š ž` are `ts tʃ dz dʒ ʃ ʒ`; `h` is `x`;
//! * loans without a mark of their own are known by being shared with other languages (`data/lv_intl.txt`, `shared_stem`);
//! * a doubled consonant is long; `n` before `k g` is `ŋ`;
//! * `v` before a consonant or at the end is the glide `w`; word-final `-šs -žs` is one sibilant;
//! * `j` between a consonant and a consonant or the end palatalizes the consonant (`rupjš` `rupʲʃ`);
//! * obstruent clusters assimilate in voicing (regressive).

use crate::Out;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "komats";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "beː", "tseː", "deː", "eː", "ef", "ɡeː", "xaː", "iː", "jɔt", "kaː", "el", "em", "en", "oː", "peː", "kuː",
    "er", "es", "teː", "uː", "veː", "dubultveː", "iks", "iɡrek", "zeː",
]);

/// Words stressed on the second syllable: compounds with ne- jeb- ik- vis- (neviens, jebkurš, vislabāk) and some adverbs and greetings.
fn second_stress(w: &str) -> bool {
    const WORDS: &[&str] = &[
        "kāpēc", "tāpēc", "tāpat", "tepat", "turpat", "tikpat", "šepat", "paldies", "uzreiz", "mazliet", "vismaz", "nemaz", "nekā", "joprojām", "pavisam", "vienalga", "patiešām", "arvien", "aizvien",
        "labdien", "labrīt", "labvakar", "pagalam", "diemžēl", "nevienmēr",
    ];
    let form = |x: &str| {
        ["kas", "kad", "kur", "ko", "kam", "kurš", "kura", "kuru", "kuras", "kuram", "kurai", "kurā", "kuri", "kāds", "kāda", "kādu", "kādas", "kādam", "kādai", "kādā", "kādi", "kādus", "kādiem", "kādos", "kādām", "kādīgi"].contains(&x)
            || ["viens", "viena", "vienu", "vienas", "vienam", "vienai", "vienā", "vien", "vieni", "vienus"].contains(&x)
    };
    WORDS.contains(&w)
        || ["ne", "jeb", "ik"].iter().any(|p| w.strip_prefix(p).is_some_and(form))
        || w.strip_prefix("vis").is_some_and(|x| ["āk", "ākais", "ākā", "āko", "ākie", "ākās", "ākajā", "ākajam", "ākajiem"].iter().any(|e| x.ends_with(e)) || ["pirms", "kaut", "apkārt", "notaļ", "beidzot", "kārtībā"].contains(&x))
        || w.starts_with("pusotr")
}

/// Is the e of this nominative in -s open, as in its other forms (cilvēks as cilvēka)? Not mežs, ūdens, piemērs.
fn broad(w: &str) -> bool {
    // native nouns and adjectives of one syllable in -s and participles in -ts, whose other forms have a back vowel (bērza, vēla, celta). Not
    // loans (stress, temps, metrs), the feminines klēts and vēsts, nor the future (cels, dzers), which keep a closed e
    const ONE: &[&str] = &[
        "bērzs", "vēls", "sērs", "velns", "vēss", "jērs", "šķēps", "tēls", "krekls", "mēsls", "lēts", "vergs", "rēgs", "sesks", "celms", "gļēvs", "mēms", "ērms", "tērps", "trekns",
        "lemts", "celts", "ņemts", "slēgts", "slēpts", "dzēsts", "vērsts", "nests", "mests", "plēsts", "sperts", "ķerts", "dzerts", "šķelts", "smelts", "svērts", "bērts", "tverts", "vērpts", "cepts", "degts", "segts", "sēts",
    ];
    if matches!(w, "pērn" | "vēl" | "žēl" | "vienmēr") || ONE.contains(&w) {
        return true;
    }
    const STEMS: &[&str] = &[
        "tēv", "bērn", "dēl", "spēk", "zēn", "vec", "cilvēk", "jēl", "lēn", "lepn", "meln", "sen", "ret", "resn", "zem", "zelt", "vesel", "ezer", "grēk", "pelēk", "krēsl", "zvēr", "vēder", "mezgl", "sekl",
        "bebr", "dzelten", "pulksten", "spilven", "gredzen", "īlen", "ērt", "met", "skolēn", "vērt", "svēt", "grezn", "dzestr",
    ];
    w.strip_suffix('s').is_some_and(|x| STEMS.iter().any(|s| x == *s || x.ends_with(s) && s.chars().count() > 3)) || ["laikmets", "priekšmets", "diemžēl"].contains(&w)
}

/// Function words read without a stress mark.
const UNSTRESSED: &[&str] = &[
    "un", "ir", "es", "tu", "uz", "no", "ar", "pa", "pie", "par", "pēc", "bet", "vai", "ka", "kā", "ne", "arī", "līdz",
    "jo", "kad", "tas", "tā", "to", "ko", "kas", "man", "mans", "viņš", "viņa",
];

const BACK: &str = "aāoōuū";
const FRONT: &str = "eēiī";

fn voiced_of(p: &str) -> &'static str {
    match p {
        "p" => "b", "t" => "d", "c" => "ɟ", "k" => "ɡ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "x" => "h", "ts" => "dz",
        "tʃ" => "dʒ",
        _ => "",
    }
}

fn voiceless_of(p: &str) -> &'static str {
    match p {
        "b" => "p", "d" => "t", "ɟ" => "c", "ɡ" => "k", "v" => "f", "z" => "s", "ʒ" => "ʃ", "h" => "x", "dz" => "ts",
        "dʒ" => "tʃ",
        _ => "",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum K {
    V,
    Son,
    Obs,
}

struct Seg {
    ph: String,
    k: K,
}

fn seg(ph: &str, k: K) -> Seg {
    Seg { ph: ph.to_string(), k }
}

/// Native diphthongs; any other pair of vowel letters is a hiatus, which native stems do not have.
const DIPH: &[&str] = &["ai", "au", "ei", "ie", "ui", "iu", "eu", "oi", "ou"];
/// Prefixes after which a vowel-initial stem makes a hiatus in a native word (`neatkarīgs`, `pieaugt`, `jāatbild`).
const PREFIXES: &[&str] = &["ne", "pa", "sa", "no", "pie", "aiz", "uz", "iz", "at", "ap", "pār", "jā", "ie"];

/// Parts of international compounds inside a word.
const LOAN_PARTS: &[&str] = &["skop", "drom", "olog", "oloģ", "katalog", "epilog", "nekrolog", "sport", "import", "eksport", "diplom", "ronom", "onom", "programm"];

/// A loan-shaped word keeps `o`: Latvian `o` is the diphthong `uo` in native words and a plain vowel in loans.
/// Loan marks: letters foreign to native vocabulary, a vowel hiatus (`radio`, `periods`, `okeāns`), an
/// international prefix or stem (`trans- inter- auto- tele- pro(g|j|c|d|b|f)- eiro- termo- kilo- sport-`, `kom-`, `kon-` + consonant), and
/// international endings with their case forms (`-ors -ons -ija -ists -isms -ents -ments -āls -ūra -metrs -tīvs`, the
/// Latin months in `-bris`).
fn loan_shape(c: &[char]) -> bool {
    let w: String = c.iter().collect();
    // plain loans without such a mark: krona, simbols (Wiktionary krōna, simbɔls); not kronis (uo)
    if w.starts_with("simbol") || ["kron", "zon", "kod"].iter().find_map(|p| w.strip_prefix(p)).is_some_and(|e| ["a", "as", "ai", "u", "ā", "ām", "ās"].contains(&e)) || w == "kods" {
        return true;
    }
    // games, months and other loans no list of shared stems has
    if ["basketbol", "volejbol", "beisbol", "koledž", "novembr", "velo", "tonn", "boks", "šovbizn"].iter().any(|p| w.starts_with(p)) || ["šovs", "šova", "šovu", "šovā", "šovam", "šovi", "šoviem"].contains(&w.as_str()) {
        return true;
    }
    // native: kantoris, Madona, kopējs (but kopēt), projām
    if w.starts_with("kantor") || w.starts_with("madon") && !w.contains("nn") || w.starts_with("projām") {
        return false;
    }
    if c.iter().any(|x| matches!(x, 'f' | 'h' | 'x' | 'w' | 'y' | 'q')) {
        return true;
    }
    let vowel = |x: char| "aāeēiīoōuū".contains(x);
    for k in 1..c.len() {
        let pair: String = c[k - 1..=k].iter().collect();
        if !vowel(c[k - 1]) || !vowel(c[k]) || c[k - 1] == c[k] || DIPH.contains(&pair.as_str()) {
            continue;
        }
        let ie_before = k >= 2 && c[k - 2] == 'i' && c[k - 1] == 'e';
        let at_prefix = PREFIXES.iter().any(|p| p.chars().count() == k && w.starts_with(p));
        if !ie_before && !at_prefix {
            return true;
        }
    }
    let starts = [
        "trans", "inter", "auto", "tele", "elektr", "prog", "proj", "proc", "prod", "prob", "prof", "eiro", "termo", "kilo", "sport", "modern", "metod",
        "mobil", "anatom",
    ];
    // no native word begins with dž (džokejs, Džons)
    if starts.iter().any(|p| w.starts_with(p)) || w.starts_with("dž")
        || LOAN_PARTS.iter().any(|p| w.contains(p) && !(*p == "skop" && w.starts_with("skop")))
        || LOAN_FIRST.iter().any(|p| w.starts_with(p) && w.len() > p.len())
        || loan_ending(&w)
        || shared_stem(c)
        // or- before a consonant, op-, ob-: ordenis, orķestris, opera, optika, objekts
        || c.len() > 3 && c[0] == 'o' && (matches!(c[1], 'p' | 'b') || c[1] == 'r' && !vowel(c[2]))
        || w.starts_with("kon") && c.get(3).is_some_and(|&x| !vowel(x))
        || w.starts_with("kom")
    {
        return true;
    }
    // stems with their case endings
    const STEMS: &[&str] = &["or", "on", "ij", "ist", "ism", "ent", "āl", "ūr", "br", "metr", "tīv"];
    const ENDS: &[&str] = &["s", "a", "u", "ā", "i", "ī", "as", "ai", "am", "ām", "ās", "us", "iem", "is", "e", "es", "ē", "ei", "ēm", "ēs"];
    let stem_ok = |st: &str| {
        ENDS.iter().any(|e| {
            let end = format!("{st}{e}");
            w.ends_with(&end) && w.chars().count() > end.chars().count() + 1
        })
    };
    // -ors -ons -ūra -āls need a second syllable before them (`kora`, `jūra`, `māls` are native-shaped)
    STEMS.iter().any(|st| match *st {
        "br" => stem_ok("br") && w.contains("mbr") || w.contains("oktobr"),
        "ist" | "ism" | "ent" | "ij" | "metr" | "tīv" => stem_ok(st),
        // the nominative -ors -ons of two syllables is a loan too (`dators`, `motors`, `vagons`)
        "or" | "on" if w.ends_with(&format!("{st}s")) => true,
        // native nouns in -onis -one (pilsonis, ģerbonis, varone)
        "on" if ["onis", "one", "ones", "onei", "onē", "onēm", "onēs"].iter().any(|e| w.ends_with(e)) => false,
        _ => stem_ok(st) && c.iter().filter(|&&x| vowel(x)).count() >= 3,
    })
}

/// First parts of international compounds in `-o`, and stems shared by many languages that stand first in compounds (`kinozāle`, `neiroķirurgs`,
/// `personvārds`). A list by hand, without a source of its own.
const LOAN_FIRST: &[&str] = &[
    "kino", "velo", "moto", "foto", "neiro", "vibro", "mikro", "makro", "hidro", "narko", "mono", "pseido", "orto", "turbo", "porno", "retro", "person",
    "norm", "projekt", "romān", "motor", "robot", "protest", "produkt", "protokol", "likumprojekt",
];

/// The word in one spelling for all languages: no length and palatal marks, one letter for the sounds of c s z, of i j y, of v w.
fn folded(w: &str) -> String {
    let mut out = String::new();
    for c in w.chars() {
        let c = match c {
            'ā' => 'a', 'ē' => 'e', 'ī' | 'j' | 'y' => 'i', 'ō' => 'o', 'ū' => 'u', 'č' | 'c' | 'š' | 'ž' | 'z' => 's', 'ģ' => 'g', 'ķ' => 'k',
            'ļ' => 'l', 'ņ' => 'n', 'ŗ' => 'r', 'w' => 'v', 'h' => continue,
            'x' => {
                out.push('k');
                's'
            }
            c => c,
        };
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

/// Is the stem of the word (without case ending and the commonest suffixes) one that at least three groups of languages
/// share: romāns, tomāts, kino? `data/lv_intl.txt` has such stems with an `o`; `+`: shared by five groups and more.
fn shared_stem(c: &[char]) -> bool {
    static T: OnceLock<HashMap<&'static str, bool>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let lines = include_str!("../data/lv_intl.txt").lines().filter(|l| !l.starts_with('#'));
        lines.map(|l| l.strip_suffix('+').map_or((l, false), |k| (k, true))).collect()
    });
    const ENDS: &[&str] = &[
        "ajam", "ajā", "iem", "ais", "ies", "as", "ai", "am", "ām", "ās", "us", "is", "es", "ei", "ēm", "ēs", "os", "ie", "ij", "s", "a", "u", "ā", "i",
        "ī", "e", "ē", "š", "o",
    ];
    const SUFFIXES: &[&str] = &["iņ", "īt", "niec", "niek", "isk", "ist", "ism", "ēt", "ēj", "īb"];
    let w: String = c.iter().collect();
    let len = |s: &str| s.chars().count();
    let stem = ENDS.iter().find_map(|e| w.strip_suffix(e).filter(|s| len(s) >= 3)).unwrap_or(&w);
    // -iņ- -oņ- (somiņa, mežonis) and -īt- (solīts, a participle) are Latvian suffixes: only the stem before them counts
    let mut stems = if stem.ends_with('ņ') || stem.ends_with("īt") { vec![] } else { vec![folded(stem)] };
    // Latvian morphology that looks like a loan: gerunds and infinitives in -ot(ies) (sakot), the prefix no- (novēlēt), the
    // demonstrative šo- before a time of day or year (šorīt), the conjunction tomēr
    let time = w.strip_prefix("šo").is_some_and(|r| ["rīt", "dien", "vakar", "nakt", "reiz", "brīd", "gad", "vasar", "ruden", "ziem"].iter().any(|t| r.starts_with(t)));
    // one o; the ending of kāroto, novēro does not count
    let one_o = w.strip_suffix("os").or(w.strip_suffix('o')).unwrap_or(&w).matches('o').count() == 1;
    if w.ends_with("ot") || w.ends_with("oties") || time || w == "tomēr" || w.starts_with("no") && one_o {
        return false;
    }
    // -o is an ending (ceļo, plāno); kino, kazino, metro are in the list as whole words and have no long or palatal letter
    if w.ends_with('o') && w.chars().all(|x| x.is_ascii()) {
        stems.push(folded(&w));
    }
    stems.extend(SUFFIXES.iter().filter_map(|x| stem.strip_suffix(x)).filter(|s| len(s) >= 4).map(folded));
    // the o of a native suffix (matots, degošs, mironis, skaņotājs): only a stem known everywhere is a loan (pilots, robots)
    let native = one_o
        && c.iter().position(|&x| x == 'o').is_some_and(|k| {
            let after: String = c[k + 1..].iter().collect();
            k >= 3
                && (["jum", "šan", "tāj", "tav", "tn", "kl", "ņ", "sies", "siet", "sim"].iter().any(|x| after.starts_with(x))
                    || ["n", "t", "š"].iter().any(|x| after.strip_prefix(x).is_some_and(|e| *x == "n" && e != "s" && ENDS.contains(&e) || *x != "n" && ENDS.contains(&e))))
        });
    stems.iter().any(|k| t.get(k.as_str()).is_some_and(|&strong| strong || !native))
}

/// `-itāte -ācija -oze` are endings of loans of three syllables and more (`popularitāte`, `acidoze`). Only the forms of -oze that
/// native nouns in -oza (`garoza`: `garozu`, `garozē`) do not have.
fn loan_ending(w: &str) -> bool {
    w.chars().filter(|x| "aāeēiīoōuū".contains(*x)).count() >= 3
        && (w.contains("itāt") || w.contains("ācij") || ["oze", "ozes", "ozei", "ozēm"].iter().any(|e| w.ends_with(e)))
}

/// A loan verb of the `-ēt` class (`organizēt`, `izolēta`, `programmēja`), a loan adjective in `-isks`
/// (`loģisks`, `politiskā`) or a noun in `-ika` (`loģika`) keeps `o` outside the native prefix `no-`
/// (`novērtēt`, `notika` are native; native `-ēt` verbs and `-isks` adjectives such as `redzēt`, `latvisks`
/// have no `o` in the stem).
fn et_loan(c: &[char]) -> bool {
    let w: String = c.iter().collect();
    if ["kopējs", "kopēja", "kopējā", "kopējo", "kopējais", "kopējie", "kopējās", "kopējos", "kopējam", "kopējiem", "kopējām", "kantorī"].contains(&w.as_str()) {
        return false;
    }
    let ika = ["ika", "ikas", "iku", "ikā", "ikai", "ikām", "ikās"].iter().any(|e| w.ends_with(e) && w.len() > e.len() + 2);
    // -ējs -ēja make agent nouns of native verbs (robežpārkāpējs), -niecisks adjectives of native nouns in -nieks
    let isk = w.contains("isk") && !w.contains("niecisk");
    let et = (1..c.len()).any(|k| c[k - 1] == 'ē' && (matches!(c[k], 't' | 'š') || c[k] == 'j' && k >= 3 && c[k - 2] == 'z' && c[k - 3] == 'i'));
    (et || isk || ika)
        && c.iter().enumerate().any(|(k, &x)| x == 'o' && !no_prefix(&c[..k]) && !ending_o(c, k))
}

/// Is the `o` after these letters the one of the prefix `no-`, alone or after `ne-`, `paš-` (`nenovērtēt`, `pašnovērtējums`)?
fn no_prefix(before: &[char]) -> bool {
    matches!(before, ['n'] | ['n', 'e', 'n'] | ['p', 'a', 'š', 'n'])
}

/// The `o` of a native ending, `uo` in loans too: the definite adjectives and participles in `-o` (`ārējo`, `aktuālāko`,
/// `politisko`), the participles in `-jot -joties -jošs` (`nekavējoties`, `organizējot`) and the locative `džungļos`.
fn ending_o(c: &[char], k: usize) -> bool {
    let (before, after): (String, String) = (c[..k].iter().collect(), c[k + 1..].iter().collect());
    after.is_empty() && ["āk", "isk", "ēj", "īg", "āl", "īv", "oš", "uš", "am", "ām", "ēt", "āt", "īt"].iter().any(|e| before.ends_with(e))
        || before.ends_with(['ļ', 'ņ']) && after == "s"
        || before.ends_with('j') && (after == "t" || after == "ties" || after.starts_with('š'))
}

/// Is the `o` of a loan long? Before one consonant and a case ending it is, by the consonant (telefons, autors, dialogs,
/// ekonoms), before `-ija` (harmonija, melodija, not kopija), `-isks -ika -iķis` (elektronisks, erotika, not tropisks) and at the
/// end (radio). Short: doktors, humors, marmors, Džona, dons, gotika and the short `-droms -hroms -broms`.
fn long_o(c: &[char], k: usize) -> bool {
    let after: String = c[k + 1..].iter().collect();
    let before: String = c[..k].iter().collect();
    let Some(x) = after.chars().next() else { return c.len() > 3 };
    let rest = &after[x.len_utf8()..];
    let ending = ["s", "a", "u", "ā", "i", "ī", "as", "ai", "am", "ām", "ās", "us", "os", "iem", "e", "es", "ē", "ei", "ēm"].contains(&rest);
    if ["dokt", "hum", "marm", "dž"].iter().any(|p| before.ends_with(p)) || ["d", "g", "p"].contains(&before.as_str()) && !after.starts_with('z') {
        return false;
    }
    match x {
        'n' | 'r' | 'z' | 'd' if ending => true,
        'g' if ending => before.ends_with('l'),
        'm' if ending => !["dr", "hr", "br"].iter().any(|p| before.ends_with(p)),
        'n' | 'r' | 'z' | 'd' | 'm' | 'f' | 'l' | 'ģ' if rest.starts_with("ij") => true,
        'n' | 'r' | 'd' | 'm' | 'f' | 't' => ["isk", "ik", "iķ"].iter().any(|p| rest.starts_with(p)),
        _ => false,
    }
}

pub fn word(w: &str) -> String {
    let lw = w.to_lowercase();
    if lw.contains('-') {
        return lw.split('-').filter(|p| !p.is_empty()).map(word).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("");
    }
    let c: Vec<char> = lw.chars().filter(|c| c.is_alphabetic()).collect();
    if c.is_empty() {
        return String::new();
    }
    // (pērkons thunder is native)
    let shape = loan_shape(&c) && !lw.starts_with("pērkon");
    let loan = shape || et_loan(&c);
    let et_only = loan && !shape;
    let mut segs: Vec<Seg> = Vec::new();
    let n = c.len();
    let mut i = 0;
    while i < n {
        let ch = c[i];
        let nx = c.get(i + 1).copied();
        match ch {
            'a' => segs.push(seg("a", K::V)),
            'ā' => segs.push(seg("aː", K::V)),
            'e' | 'ē' => {
                // the vowel of the following syllable
                let next = |i: usize| (i + 1..n).find(|&k| BACK.contains(c[k]) || FRONT.contains(c[k]));
                let before_back = |i: usize| next(i).map_or_else(|| broad(&lw), |k| BACK.contains(c[k]));
                // an open e opens the one before it in vesels, ezera, pelēks
                let both = ["vesel", "ezer", "pelēk", "vēder", "dzelten", "gredzen"].iter().any(|s| lw.starts_with(s));
                // j and the palatals keep it closed: dejot, zvejot, ceļo (eļļa is open)
                let palatal = matches!(nx, Some('j' | 'ļ' | 'ņ' | 'ķ' | 'ģ')) && c.get(i + 2) != Some(&'ļ');
                // the suffix -ē- of verbs stays closed in what is made of the infinitive stem: vēlēšana, uzvarētājs, varēšu (not mētāju)
                let after: String = c[i + 1..].iter().collect();
                let suffix = ch == 'ē' && c[..i].iter().any(|x| BACK.contains(*x) || FRONT.contains(*x)) && !lw.contains("mētāj")
                    && (["šan", "tāj", "jum"].iter().any(|s| after.starts_with(s)) || after == "šu");
                let open = !palatal && !suffix && (before_back(i) || both && next(i).is_some_and(|k| matches!(c[k], 'e' | 'ē') && before_back(k))) && !loan;
                let (s, l) = if open { ("æ", "æː") } else { ("ɛ", "ɛː") };
                segs.push(seg(if ch == 'ē' { l } else { s }, K::V));
            }
            'i' | 'ī' => {
                if ch == 'i' && nx == Some('e') {
                    segs.push(seg("ie", K::V));
                    i += 1;
                } else {
                    segs.push(seg(if ch == 'ī' { "iː" } else { "i" }, K::V));
                }
            }
            'o' => segs.push(seg(if loan && !(et_only && i == 1 && c[0] == 'n') && !ending_o(&c, i) { if long_o(&c, i) { "oː" } else { "o" } } else { "uo" }, K::V)),
            'ō' => segs.push(seg("oː", K::V)),
            'u' | 'ū' => segs.push(seg(if ch == 'ū' { "uː" } else { "u" }, K::V)),
            'b' => segs.push(seg("b", K::Obs)),
            // ck in names (Blacks, Rock); Latvian -ck- before a vowel is c + k (Trockis)
            'c' if nx == Some('k') && !c.get(i + 2).is_some_and(|&x| BACK.contains(x) || FRONT.contains(x)) => {}
            'c' => segs.push(seg("ts", K::Obs)),
            'č' => segs.push(seg("tʃ", K::Obs)),
            'd' => {
                if nx == Some('z') {
                    segs.push(seg("dz", K::Obs));
                    i += 1;
                } else if nx == Some('ž') {
                    segs.push(seg("dʒ", K::Obs));
                    i += 1;
                } else {
                    segs.push(seg("d", K::Obs));
                }
            }
            'f' => segs.push(seg("f", K::Obs)),
            'g' => segs.push(seg("ɡ", K::Obs)),
            'ģ' => segs.push(seg("ɟ", K::Obs)),
            'h' => segs.push(seg("x", K::Obs)),
            'j' => segs.push(seg("j", K::Son)),
            'k' => segs.push(seg("k", K::Obs)),
            'ķ' => segs.push(seg("c", K::Obs)),
            'l' => segs.push(seg("l", K::Son)),
            'ļ' => segs.push(seg("ʎ", K::Son)),
            'm' => segs.push(seg("m", K::Son)),
            'n' => segs.push(seg(if matches!(nx, Some('k' | 'g')) { "ŋ" } else { "n" }, K::Son)),
            'ņ' => segs.push(seg("ɲ", K::Son)),
            'p' => segs.push(seg("p", K::Obs)),
            'r' => segs.push(seg("r", K::Son)),
            's' => segs.push(seg("s", K::Obs)),
            'š' => segs.push(seg("ʃ", K::Obs)),
            't' => segs.push(seg("t", K::Obs)),
            'v' | 'w' => {
                // coda v (before a consonant or at the end) is a glide
                let coda = !matches!(nx, Some(x) if BACK.contains(x) || FRONT.contains(x));
                segs.push(seg(if coda { "w" } else { "v" }, K::Son));
            }
            'x' => {
                segs.push(seg("k", K::Obs));
                segs.push(seg("s", K::Obs));
            }
            'y' => segs.push(seg("i", K::V)),
            'z' => segs.push(seg("z", K::Obs)),
            'ž' => segs.push(seg("ʒ", K::Obs)),
            'q' => segs.push(seg("k", K::Obs)),
            _ => {}
        }
        // doubled consonant: long
        if let Some(last) = segs.last() {
            if last.k != K::V && c.get(i + 1) == Some(&ch) && !matches!(ch, 'd' | 'j') {
                let k = last.k;
                let ph = format!("{}ː", last.ph);
                segs.pop();
                segs.push(Seg { ph, k });
                i += 1;
            }
        }
        i += 1;
    }
    // -šs / -žs at the end of a word: one sibilant (ašs, ciešs)
    if let [.., b, s] = &mut segs[..] {
        if s.ph == "s" && matches!(b.ph.as_str(), "ʃ" | "ʒ" | "ts" | "tʃ") {
            if b.ph == "ʒ" {
                b.ph = "ʃ".into();
            }
            segs.pop();
        }
    }
    // j between a consonant and a consonant or the end is the consonant's palatalization: rupjš rupʲʃ,
    // skumjš skumʲʃ (every such word in the Wiktionary pronunciations); the palatalized stop then takes the
    // voicing of what follows like any other (klēpjdators klɛːbʲdators)
    let mut j = 1;
    while j < segs.len() {
        if segs[j].ph == "j" && segs[j - 1].k != K::V && segs.get(j + 1).is_none_or(|s| s.k != K::V) {
            segs[j - 1].ph.push('ʲ');
            segs.remove(j);
        } else {
            j += 1;
        }
    }
    // regressive voicing assimilation in obstruent clusters
    for j in (0..segs.len().saturating_sub(1)).rev() {
        if segs[j].k == K::Obs && segs[j + 1].k == K::Obs {
            let nx = segs[j + 1].ph.clone();
            let nxb = nx.trim_end_matches(['ː', 'ʲ']);
            let want_voiced = !voiceless_of(nxb).is_empty();
            let cur = segs[j].ph.clone();
            let curb = cur.trim_end_matches(['ː', 'ʲ']);
            let rep = if want_voiced { voiced_of(curb) } else { voiceless_of(curb) };
            if !rep.is_empty() {
                let suffix = &cur[curb.len()..];
                segs[j].ph = format!("{rep}{suffix}");
            }
        }
    }
    let mut out = String::new();
    // 0: the next vowel is stressed
    let mut wait = if UNSTRESSED.contains(&lw.as_str()) { segs.len() } else { usize::from(second_stress(&lw)) };
    for (i, sg) in segs.iter().enumerate() {
        // (ai, au, ei are two of these)
        if sg.k == K::V && !(i > 0 && segs[i - 1].k == K::V) {
            if wait == 0 {
                out.push('ˈ');
                wait = segs.len();
            }
            wait = wait.saturating_sub(1);
        }
        out.push_str(&sg.ph);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 20] = [
    "nulle", "viens", "divi", "trīs", "četri", "pieci", "seši", "septiņi", "astoņi", "deviņi", "desmit", "vienpadsmit",
    "divpadsmit", "trīspadsmit", "četrpadsmit", "piecpadsmit", "sešpadsmit", "septiņpadsmit", "astoņpadsmit",
    "deviņpadsmit",
];
const STEM: [&str; 10] = ["", "vien", "div", "trīs", "četr", "piec", "seš", "septiņ", "astoņ", "deviņ"];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    if h > 0 {
        out.push(if h == 1 { "simts".to_string() } else { format!("{}simt", STEM[h]) });
    }
    if r >= 20 {
        out.push(format!("{}desmit", STEM[r / 10]));
        if r % 10 > 0 {
            out.push(ONES[r % 10].to_string());
        }
    } else if r > 0 || h == 0 {
        out.push(ONES[r].to_string());
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d.to_digit(10).unwrap() as usize].to_string()).collect();
    }
    let mut rest = n;
    for (div, one, many) in [(1_000_000_000u128, "miljards", "miljardi"), (1_000_000, "miljons", "miljoni")] {
        let g = rest / div;
        if g > 0 {
            below_1000(g, &mut out);
            out.push(if g == 1 { one.to_string() } else { many.to_string() });
            rest %= div;
        }
    }
    let t = rest / 1000;
    if t > 0 {
        if t == 1 {
            out.push("tūkstotis".to_string());
        } else {
            below_1000(t, &mut out);
            out.push("tūkstoši".to_string());
        }
        rest %= 1000;
    }
    if rest > 0 || n == 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "procenti",
        '$' => "dolāri",
        '€' => "eiro",
        '£' => "sterliņu mārciņas",
        '&' => "un",
        '+' => "plus",
        '@' => "at",
        '°' => "grādi",
        '=' => "vienāds",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Lv)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("māja", "mˈaːja"), ("ļoti", "ʎˈuoti"), ("ziema", "zˈiema"), ("jūra", "jˈuːra"),
            ("ģimene", "ɟˈimɛnɛ"), ("pulkstenis", "pˈulkstɛnis"), ("ceļš", "tsˈɛʎʃ"), ("cilvēks", "tsˈilvæːks"),
            ("un", "un"), ("dzeltens", "ʣˈæltæns"), ("rupjš", "rˈupʲʃ"), ("skumjš", "skˈumʲʃ"), ("dobjš", "dˈuopʲʃ"),
            ("kurpju", "kˈurpju"), ("neviens", "nɛvˈiens"), ("nekad", "nækˈad"), ("vislabāk", "vislˈabaːk"), ("aizvien", "aizvˈien"), ("mežs", "mˈɛʃ"), ("vecs", "vˈæʦ"), ("vesela", "vˈæsæla"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn loan_o() {
        // o is uo in native words (also in the prefix no-) and o in loans, marked by hiatus, prefix or ending
        for (w, e) in [
            ("ozols", "ˈuozuols"), ("skolotājs", "skˈuoluotaːjs"), ("notika", "nˈuotika"), ("novērtēt", "nˈuovɛːrtɛːt"),
            ("radio", "rˈadioː"), ("autobuss", "ˈautobusː"), ("organizēt", "ˈorɡanizɛːt"), ("logika", "lˈoɡika"),
            ("korespondents", "kˈorɛspondɛnʦ"), ("novembrī", "nˈovɛmbriː"), ("neatkarīgs", "nˈæatkariːks"),
            // native endings keep uo, also in loans; pērkons is native
            ("ārējo", "ˈaːrɛːjuo"), ("aktuālāko", "ˈaktuaːlaːkuo"), ("nekavējoties", "nˈækavɛːjuoties"), ("pērkona", "pˈæːrkuona"),
            ("dators", "dˈatoːrs"), ("telefons", "tˈɛlɛfoːns"),
            ("bioloģija", "bˈioloːɟija"), ("kantoris", "kˈantuoris"), ("doktors", "dˈoktors"), ("roka", "rˈuoka"),
            // loans known by being shared with other languages, their suffixes and compounds
            ("romāns", "rˈomaːns"), ("tomāts", "tˈomaːʦ"), ("kino", "kˈinoː"), ("despots", "dˈɛspoʦ"), ("Dobele", "dˈuobɛlɛ"), ("romāniņš", "rˈomaːniɲʃ"),
            ("kinozāle", "kˈinozaːlɛ"), ("acidoze", "ˈatsidoːzɛ"), ("popularitāte", "pˈopularitaːtɛ"),
            // native: suffixes with o, agent nouns, stems that look like a loan
            ("matots", "mˈatuoʦ"), ("tomēr", "tˈuomɛːr"), ("novēro", "nˈuovæːruo"), ("kāroto", "kˈaːruotuo"), ("šorīt", "ʃˈuoriːt"),
            ("ceļo", "tsˈɛʎuo"), ("dejot", "dˈɛjuot"), ("bērzs", "bˈæːrss"), ("vēl", "vˈæːl"), ("klēts", "klˈɛːʦ"), ("stress", "strˈɛsː"), ("temps", "tˈɛmps"), ("cels", "tsˈɛls"), ("celts", "tsˈælʦ"), ("sakot", "sˈakuot"), ("vēlējos", "vˈɛːlɛːjuos"), ("degošs", "dˈæɡuoʃ"), ("pilsonis", "pˈilsuonis"), ("robežpārkāpējs", "rˈuobæʃpaːrkaːpɛːjs"),
            ("skops", "skˈuops"), ("tornis", "tˈuornis"), ("kopējs", "kˈuopɛːjs"),
        ] {
            assert_eq!(p(w), e, "{w}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(crate::num::cardinal(2025, Lang::Lv).join(" "), "divi tūkstoši divdesmit pieci");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
