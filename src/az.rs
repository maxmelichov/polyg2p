//! Azerbaijani grapheme-to-phoneme: Latin script (the 1991 orthography) to IPA. Rules only.
//!
//! Notation follows espeak-ng's `az` voice: `æ` for ə, `ɯ` for ı, `œ y` for ö ü, `ɟ` for g and `c` for k
//! next to a front vowel, `ɡ` for q (and g next to a back vowel), `dʒ tʃ ʃ ʒ` for c ç ş j, `ɣ` for ğ, dark
//! `ɫ` for l next to a back vowel, `x` for x, `j` for y.
//!
//! Stress is on the last syllable (`saɫˈam`, `dænˈiz`) unless something puts it earlier, and the leftmost of these wins:
//! a word with a stress of its own (`ROOTS`: question words, adverbs, country names, loans), the syllable before an
//! unstressable suffix (negative -ma, copula -dır, -ca, -la, the person ending -san), the loan endings -iya, -ika, -tor
//! and the surnames in -ov(a) -yev(a).
//!
//! At the end of a word or of a stem before a consonant suffix (the orthoepy norms of 2021, 3.6, 3.10-3.12):
//! * the k of a native word of two or more syllables is the voiceless `ç` (`çörək` tʃœɾˈæç, `birlikdə` biɾliçdˈæ; not `tək`, nor loans);
//! * b c d g are voiceless, but for the words of one syllable with one final consonant (`cavab` dʒavˈap, `kəndlər` cæntlˈæɾ; `ad` ˈad);
//! * q is `x` after a back vowel (`almaq`), `k` after a front vowel or a consonant and in -loq (`müttəfiq`, `şərq`, `filoloq`: loans).
//!
//! The yy of the endings -iyyat, -iyyət, -iyyə is one `j`; qq is `kɡ` (`doqquz` dokɡˈuz).
//!
//! Differences from espeak, on purpose: a q at the end of a stem is `x` (`almaq` aɫmˈax, `balıqçı` baɫɯxtʃˈɯ; espeak `ɡ` before a suffix), n is `ŋ` before a velar (`bank`); ğ is `ɣ` between vowels (espeak drops it and lengthens the
//! vowel: ağac `ˈaːdʒ`; the Wiktionary data and the spelling keep a consonant), and a `k` is `c`
//! only next to a front vowel (espeak writes `c` for any intervocalic k and `ç` for a final one).
//!
//! The vowel next to the consonant decides front/back: the following vowel if any, else the one before.
//! Not modelled: the many dialect variants the gold lists (`kitab` also `ctʰaf`), the shortening of
//! unstressed vowels, vowel lengthening before ğ.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "tam";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "a", "be", "ʤe", "de", "e", "fe", "ɡe", "he", "i", "ʒe", "ke", "el", "em", "en", "o", "pe", "ɡe", "er", "se", "te", "u", "ve", "dublve", "iks", "je", "ze",
]);

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'ə' | 'i' | 'ı' | 'o' | 'ö' | 'u' | 'ü')
}

fn is_front(c: char) -> bool {
    matches!(c, 'e' | 'ə' | 'i' | 'ö' | 'ü')
}

/// Words with a stress of their own (`'` before the stressed syllable), which stays there before suffixes.
#[rustfmt::skip]
const ROOTS: &[&str] = &[
    // pronouns, question words, adverbs, conjunctions
    "'deyil", "'hələ=", "haram", "bahadır", "çuğundur", "nümayəndə", "'dünən", "'sadəcə", "'sabah", "'harada", "'haradan", "'haraya", "'hara", "'harda", "'hardan", "'haralı", "'haçan", "'amma", "'əgər", "'hamı", "'nəsə", "'kimsə=", "'eyni", "'yenə", "'genə", "'öncə", "'ancaq", "'bəli", "'bəzi", "'digər", "'lütfən", "'lakin", "'bəlkə",
    "'çünki", "de'yəsən", "gö'rəsən", "'daim", "'daima", "'guya", "'məsələn", "nə'inki", "'təki", "cə'vabən", "ə'sasən", "'qəlbən", "'yəni", "hal'buki", "'yaxud", "'neyçün", "'hərçənd", "'bayaq", "'indicə", "'yazın", "'qışın", "'birdən", "'mütləq", "'həmçinin", "'necə", "'nədən",
    "'ağappaq", "'qapqara", "'bambaşqa", "'yamyaşıl", "'dümdüz", "'gömgöy", "'qıpqırmızı", "'sapsarı", "'təptəzə",
    // countries, cities, peoples
    "'fransa", "uk'rayna", "'türkiyə", "ko'reya", "'ingiltərə", "bra'ziliya", "argen'tina", "'kuba", "ka'nada", "'panama", "nika'raqua", "qvate'mala", "dani'marka", "ya'mayka", "barse'lona", "a'fina", "a'dana", "'london", "'berlin", "'roma", "'praqa", "var'şava", "'tokio", "vaşinq'ton",
    "a'merika", "'afrika", "'asiya", "av'ropa", "'misir", "'çili", "'peru", "'meksika", "monte'neqro", "yu'piter", "'norveç", "'belçika", "'polşa", "'pekin", "'dehli", "'neptun", "'saturn",
    // loans
    "'dollar", "'avro", "'radio", "kom'püter", "'biznes", "av'tobus", "trol'leybus", "'avqust", "ma'ğaza", "ko'manda", "'forma", "'baza", "'kola", "e'ra", "'sıfır", "'printer", "'pasport", "ba'lina", "bale'rina", "di'lemma", "pira'mida", "e'lita", "klavia'tura", "'kimya", "'fabrik", "kra'liça", "no'tarius", "mo'lekul",
    "i'deya", "'şou", "korona'virus", "lite'ratura", "'opera", "'kino", "'foto", "'video", "'taksi", "'kafe", "'pizza", "'tennis", "'internet", "'telefon=", "'konsert", "'orqan", "prem'yera", "'cərrah=", "'krossvord", "'çempion", "'marker", "gigi'yena", "'maska",
];

#[rustfmt::skip]
const SUFFIXES: &[&str] = &[
    "lar", "lər", "ı", "i", "u", "ü", "nı", "ni", "nu", "nü", "yı", "yi", "yu", "yü", "a", "ə", "ya", "yə", "na", "nə", "da", "də", "dan", "dən", "nda", "ndə", "ndan", "ndən", "ın", "in", "un", "ün", "nın", "nin", "nun", "nün", "sı", "si", "su", "sü", "ım", "im", "um", "üm", "m", "n",
    "mız", "miz", "muz", "müz", "ımız", "imiz", "umuz", "ümüz", "lı", "li", "lu", "lü", "sız", "siz", "suz", "süz", "lıq", "lik", "luq", "lük", "çı", "çi", "çu", "çü", "ca", "cə", "la", "lə", "yla", "ylə", "dır", "dir", "dur", "dür", "sa", "sə", "kı", "ki", "dakı", "dəki", "dı", "di", "du", "dü", "am", "əm", "yam", "yəm", "san", "sən", "ıq", "ik",
];

/// Is `rest` a chain of suffixes, each of which `fits` after what stands before it (the part of `rest` already read, the suffix)?
fn suffixes(rest: &str, fits: impl Fn(&str, &str) -> bool) -> bool {
    if rest.is_empty() {
        return true;
    }
    let mut ends = vec![false; rest.len() + 1];
    ends[0] = true;
    for p in 0..rest.len() {
        if ends[p] {
            for s in SUFFIXES.iter().filter(|s| rest[p..].starts_with(**s) && fits(&rest[..p], s)) {
                ends[p + s.len()] = true;
            }
        }
    }
    ends[rest.len()]
}

fn chain(rest: &str) -> bool {
    suffixes(rest, |_, _| true)
}

/// The same after a stem, with vowel harmony and the forms that the sound before asks for: `kənd` + li, not `respub` + li + ka.
fn chain_after(stem: &[char], rest: &str) -> bool {
    let round = |c: char| matches!(c, 'o' | 'ö' | 'u' | 'ü');
    suffixes(rest, |read, s| {
        let mut before = read.chars().rev().chain(stem.iter().rev().copied());
        let Some(last) = before.next() else { return false };
        let vowel = if is_vowel(last) { Some(last) } else { before.find(|&c| is_vowel(c)) };
        let first = s.chars().next().unwrap_or(' ');
        let after_vowel = matches!(first, 'm' | 'n' | 'y') || matches!(s, "sı" | "si" | "su" | "sü");
        let joins = if is_vowel(last) { !is_vowel(first) } else { !after_vowel };
        joins && match (vowel, s.chars().find(|&c| is_vowel(c))) {
            (Some(v), Some(x)) => s == "ki" || is_front(v) == is_front(x) && (matches!(x, 'a' | 'ə') || round(v) == round(x)),
            _ => true,
        }
    })
}

fn vowels(s: &str) -> usize {
    s.chars().filter(|&c| is_vowel(c)).count()
}

/// Index of the stressed vowel among the vowels of the word.
fn stress_index(w: &str) -> usize {
    let nv = vowels(w);
    for r in ROOTS {
        let (bare, r) = r.strip_suffix('=').map_or((false, *r), |r| (true, r));
        let (a, b) = r.split_once('\'').unwrap_or((r, ""));
        if let Some(rest) = w.strip_prefix(a).and_then(|x| x.strip_prefix(b)) {
            if rest.is_empty() || !bare && a.chars().count() + b.chars().count() >= 4 && chain(rest) {
                return vowels(a);
            }
        }
    }
    let mut at: Vec<usize> = vec![];
    let mut before = |s: &str| {
        if vowels(s) > 0 {
            at.push(vowels(s) - 1);
        }
    };
    let strip = |sufs: &[&str]| sufs.iter().find_map(|s| w.strip_suffix(s));
    // loans in -iya (Almaniya, ekologiya; i and a do not meet in a native word), also before a suffix; -ika, -tor, -metr, -loq
    if let Some(p) = w.find("iya") {
        if vowels(&w[..p]) >= 1 && chain(&w[p + 3..]) && !w[..p].ends_with("yy") {
            before(&w[..p]);
        }
    }
    if let Some(s) = strip(&["ika", "metr"]) {
        before(s);
    }
    if let Some(s) = strip(&["tor", "zor", "loq", "nim"]) {
        if vowels(s) >= 2 {
            before(s);
        }
    }
    // surnames: Əliyev, Məmmədova
    if let Some(s) = strip(&["ov", "ova", "yev", "yeva"]) {
        if vowels(s) >= 2 || s.len() >= 5 && vowels(s) >= 1 {
            before(s);
        }
    }
    // the negative -ma of a finite or participial form
    #[rustfmt::skip]
    const NEG: &[&str] = &[
        "dı", "di", "dım", "dim", "dın", "din", "dıq", "dik", "dılar", "dilər", "mış", "miş", "mışam", "mişəm", "mışdı", "mişdi", "yan", "yən", "yanda", "yəndə", "yanlar", "yənlər", "dan", "dən", "yacaq", "yəcək", "yacağam", "yəcəyəm", "yacağıq", "yəcəyik", "yacaqlar", "yəcəklər", "yaraq", "yərək",
        "yıb", "yib", "yın", "yin", "sın", "sin", "sa", "sə", "sam", "səm", "san", "sən", "saq", "sək", "yasan", "yəsən", "yaq", "yək", "yım", "yim", "yınca", "yincə", "dığı", "diyi", "dığını", "diyini", "malı", "məli", "malısan", "məlisən",
    ];
    for m in ["ma", "mə"] {
        for (p, _) in w.rmatch_indices(m) {
            // a and ə do not meet in one verb form (nümayəndə)
            let harmony = !w[p + m.len()..].contains(if m == "ma" { ['ə', 'i', 'ü'] } else { ['a', 'ı', 'u'] });
            if harmony && NEG.contains(&&w[p + m.len()..]) && w[..p].chars().count() >= 2 && !["tər", "nə", "ço"].contains(&&w[..p]) {
                before(&w[..p]);
            }
        }
    }
    // present negative -mır, -mur
    for m in ["mır", "mir", "mur", "mür"] {
        if let Some(p) = w.rfind(m) {
            if ["", "am", "əm", "san", "sən", "ıq", "ik", "uq", "ük", "sınız", "siniz", "sunuz", "sünüz", "lar", "lər", "dı", "di", "du", "dü"].contains(&&w[p + m.len()..]) && w[..p].chars().count() >= 2 && !matches!(w, "dəmir" | "təmir" | "xəmir" | "mamır" | "kömür" | "kəşmir") {
                before(&w[..p]);
            }
        }
    }
    // copula and person endings
    if let Some(s) = strip(&["dır", "dir", "dur", "dür", "dırlar", "dirlər", "durlar", "dürlər"]) {
        if vowels(s) >= 2 || matches!(s, "yox" | "var" | "o" | "bu" | "nə" | "kim" | "çox" | "az") {
            before(s);
        }
    }
    if let Some(s) = strip(&["san", "sən", "sınız", "siniz", "sunuz", "sünüz"]) {
        if s.ends_with('r') && vowels(s) >= 2 || matches!(s, "siz") {
            before(s);
        }
    }
    // -ca (in the manner of, languages), -la (with)
    if let Some(s) = strip(&["ca", "cə"]) {
        if !s.ends_with(is_vowel) && !matches!(w, "incə" | "qonca" | "pəncə" | "təkcə" | "yonca" | "gəncə" | "büdcə" | "bircə" | "ləhcə" | "qarınca" | "əyləncə" | "düşüncə" | "işgəncə") {
            before(s);
        }
    }
    if let Some(s) = strip(&["la", "lə"]) {
        if vowels(s) >= 2 && !s.ends_with(is_vowel) && !s.ends_with('l') || ["ıqla", "iklə", "uqla", "üklə"].iter().any(|t| w.ends_with(t)) || w.ends_with("silə") || w == "tamamilə" {
            before(s);
        }
    }
    at.into_iter().min().unwrap_or(nv.saturating_sub(1))
}

/// Borrowed words whose final k stays a stop although their vowels agree: şərik (orthoepy norms 3.12.6), two words of the roots of şərik and mübarək,
/// European words and (`-`) endings. Those in which a back vowel and a front one meet (mübarək, tədarük, malik, katolik, Mozambik) need no list.
#[rustfmt::skip]
const K_STOP: &[&str] = &[
    "şərik", "müştərək", "təbrik", "lirik", "bişkek", "-fizik", "-linik", "-şevik", "-xnik", "-tnik", "-knik", "-trik", "-mik", "-fik", "etik", "-tetik", "-netik", "-metik", "-oetik", "-getik", "-letik", "-litik", "-ritik", "-stik", "-ntik", "-ptik",
];

/// Is the word up to its k a loan by its vowels or by `K_STOP`?
fn borrowed_k(stem: &[char]) -> bool {
    let mut v = stem.iter().rev().filter(|&&c| is_vowel(c));
    if let (Some(&b), Some(&a)) = (v.next(), v.next()) {
        if is_front(a) != is_front(b) {
            return true;
        }
    }
    let w: String = stem.iter().collect();
    K_STOP.iter().any(|k| k.strip_prefix('-').map_or(w == *k, |e| w.ends_with(e)))
}

pub fn word(lw: &str) -> String {
    let s: Vec<char> = lw.chars().collect();
    // d + a suffix in d (kənddə, mövcuddur); a dd before ı i u ü may be the long consonant of sərhəddi
    let own_d = |i: usize| s[i] == 'd' && (matches!(s.get(i + 2), Some('a' | 'ə')) || s.get(i + 3) == Some(&'r'));
    // the consonant at i closes the word, or the stem before a suffix that begins with a consonant
    let closes = |i: usize| -> bool {
        // no chain of suffixes is longer than this; the bound keeps a run of letters without spaces linear
        s.len() - i <= 24 && s.get(i + 1).is_none_or(|&c| !is_vowel(c) && (c != s[i] || own_d(i))) && chain_after(&s[..=i], &s[i + 1..].iter().collect::<String>())
    };
    let stem_vowels = |i: usize| s[..i].iter().filter(|&&c| is_vowel(c)).take(2).count();
    // b c d g are voiceless there, but not in a word of one syllable with one final consonant (ad, qab)
    let devoiced = |i: usize| closes(i) && (stem_vowels(i) == 2 || stem_vowels(i) == 1 && !is_vowel(s[i - 1]) && s[i - 1] != s[i]);
    // nearest vowel's frontness around a consonant
    let front_at = |i: usize| -> bool {
        if let Some(&v) = s[i + 1..].iter().find(|&&c| is_vowel(c)) {
            return is_front(v);
        }
        s[..i].iter().rev().find(|&&c| is_vowel(c)).is_some_and(|&c| is_front(c))
    };
    let mut ph: Vec<String> = vec![];
    for (i, &c) in s.iter().enumerate() {
        let p: &str = match c {
            'a' => "a",
            'e' => "e",
            'ə' => "æ",
            'i' => "i",
            'ı' => "ɯ",
            'o' => "o",
            'ö' => "œ",
            'u' => "u",
            'ü' => "y",
            'b' if devoiced(i) => "p",
            'b' => "b",
            'c' if devoiced(i) => "tʃ",
            'c' => "dʒ",
            'ç' => "tʃ",
            'd' if devoiced(i) => "t",
            'd' => "d",
            'f' => "f",
            'g' if devoiced(i) => if front_at(i) { "c" } else { "k" },
            'g' => if front_at(i) { "ɟ" } else { "ɡ" },
            'ğ' => "ɣ",
            'h' => "h",
            'x' => "x",
            'j' => "ʒ",
            'k' if i > 0 && matches!(s[i - 1], 'e' | 'ə' | 'i' | 'ö' | 'ü') && stem_vowels(i) == 2 && closes(i) && !borrowed_k(&s[..=i]) => "ç",
            'k' => if front_at(i) { "c" } else { "k" },
            // the q of loans at the end: after a front vowel or a consonant (müttəfiq, şərq, haqq), -loq; not in təqdim, iqlim, where the root goes on
            'q' if s.get(i + 1) == Some(&'q') && i + 2 == s.len() => "",
            'q' if s.get(i + 1) == Some(&'q') => "k",
            'q' if i > 0 && closes(i) && (i + 1 == s.len() || !is_vowel(s[i - 1]) || s[i - 1] == 'o' || stem_vowels(i) == 2) && (!matches!(s[i - 1], 'a' | 'ı' | 'o' | 'u') || s[..i].ends_with(&['l', 'o'])) => "k",
            // q at the end of a word or of a stem in -aq -ıq -uq is x (almaq aɫmˈax, balıqçı); elsewhere ɡ (nöqtə, proqram)
            'q' if i + 1 == s.len() => "x",
            'q' if i > 1 && matches!(s[i - 1], 'a' | 'ı' | 'u') && !is_vowel(s[i + 1]) && !matches!(s[i + 1], 'r' | 'q') => "x",
            'q' => "ɡ",
            'l' => if front_at(i) { "l" } else { "ɫ" },
            'm' => "m",
            'n' if matches!(s.get(i + 1), Some('q')) || matches!(s.get(i + 1), Some('k' | 'g')) && !front_at(i + 1) => "ŋ",
            'n' => "n",
            'p' => "p",
            'r' => "ɾ",
            's' => "s",
            'ş' => "ʃ",
            't' => "t",
            'v' => "v",
            'y' if i > 1 && s[i - 1] == 'i' && s.get(i + 1) == Some(&'y') && matches!(s.get(i + 2), Some('a' | 'ə')) && !lw.starts_with("niyyət") => "",
            'y' => "j",
            'z' => "z",
            'w' => "v",
            _ => "",
        };
        if !p.is_empty() {
            ph.push(p.into());
        }
    }
    let vowels = ["a", "e", "æ", "i", "ɯ", "o", "œ", "u", "y"];
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| vowels.contains(&p.as_str())).map(|(i, _)| i).collect();
    let last = nuclei.get(stress_index(lw)).or(nuclei.last()).copied();
    let mut out = String::new();
    for (i, p) in ph.iter().enumerate() {
        if Some(i) == last {
            out.push('ˈ');
        }
        out.push_str(p);
    }
    out
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["sıfır", "bir", "iki", "üç", "dörd", "beş", "altı", "yeddi", "səkkiz", "doqquz"];
const TENS: [&str; 10] = ["", "on", "iyirmi", "otuz", "qırx", "əlli", "altmış", "yetmiş", "səksən", "doxsan"];

fn below_1000(n: u128, out: &mut Vec<String>, one: bool) {
    let (h, t, u) = ((n / 100) as usize, ((n / 10) % 10) as usize, (n % 10) as usize);
    if h > 0 {
        if h > 1 || one {
            out.push(ONES[h].into());
        }
        out.push("yüz".into());
    }
    if t > 0 {
        out.push(TENS[t].into());
    }
    if u > 0 {
        out.push(ONES[u].into());
    }
}

/// The ordinal: -(ı)ncı after the last vowel of the numeral (beşinci, altıncı, onuncu, üçüncü); dörd gives dördüncü.
pub fn ordinal(n: u128) -> Option<String> {
    let s = cardinal(n).join(" ");
    let v = match s.chars().rev().find(|c| "aıoueəiöü".contains(*c))? {
        'a' | 'ı' => 'ı',
        'o' | 'u' => 'u',
        'ö' | 'ü' => 'ü',
        _ => 'i',
    };
    let link = if s.ends_with(|c| "aıoueəiöü".contains(c)) { String::new() } else { v.to_string() };
    Some(format!("{s}{link}nc{v}"))
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["sıfır".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "milyard"), ((n / 1_000_000) % 1000, "milyon"), ((n / 1000) % 1000, "min")] {
        if v > 0 {
            if !(name == "min" && v == 1) {
                below_1000(v, &mut out, true);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "faiz",
        '$' => "dollar",
        '€' => "avro",
        '£' => "funt",
        '&' => "və",
        '+' => "plyus",
        '@' => "et",
        '°' => "dərəcə",
        '=' => "bərabərdir",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("salam", "saɫˈam"),
            ("kitab", "citˈap"),
            ("yaxşı", "jaxʃˈɯ"),
            ("çox", "tʃˈox"),
            ("gözəl", "ɟœzˈæl"),
            ("məktəb", "mæctˈæp"),
            ("şəhər", "ʃæhˈæɾ"),
            ("dəniz", "dænˈiz"),
            ("böyük", "bœjˈyç"),
            ("birlikdə", "biɾliçdˈæ"),
            ("böyüklər", "bœjyçlˈæɾ"),
            ("tək", "tˈæc"),
            ("şərik", "ʃæɾˈic"),
            ("ağac", "aɣˈatʃ"),
            ("ağacdan", "aɣatʃdˈan"),
            ("ağacı", "aɣadʒˈɯ"),
            ("cavab", "dʒavˈap"),
            ("kəndlər", "cæntlˈæɾ"),
            ("rəng", "ɾˈænc"),
            ("kəndli", "cæntlˈi"),
            ("kənddə", "cæntdˈæ"),
            ("mövcuddur", "mœvdʒˈutduɾ"),
            ("addan", "addˈan"),
            ("respublika", "ɾespˈublika"),
            ("respublikası", "ɾespublikasˈɯ"),
            ("təqdim", "tæɡdˈim"),
            ("iqlim", "iɡlˈim"),
            ("loqman", "ɫoɡmˈan"),
            ("siqnalı", "siɡnaɫˈɯ"),
            ("məqsədi", "mæɡsædˈi"),
            ("üfüqdən", "yfykdˈæn"),
            ("fizik", "fizˈic"),
            ("malik", "malˈic"),
            ("akademik", "akademˈic"),
            ("katolik", "katolˈic"),
            ("bitik", "bitˈiç"),
            ("yetik", "jetˈiç"),
            ("estetik", "estetˈic"),
            ("gəlirik", "ɟæliɾˈiç"),
            ("ad", "ˈad"),
            ("adlar", "adɫˈaɾ"),
            ("addım", "addˈɯm"),
            ("qab", "ɡˈab"),
            ("doqquz", "dokɡˈuz"),
            ("haqq", "hˈak"),
            ("haqqında", "hakɡɯndˈa"),
            ("müttəfiq", "myttæfˈik"),
            ("filoloq", "fiɫˈoɫok"),
            ("şərqdə", "ʃæɾkdˈæ"),
            ("əhəmiyyət", "æhæmijˈæt"),
            ("ədəbiyyatı", "ædæbijatˈɯ"),
            ("niyyət", "nijjˈæt"),
            ("qız", "ɡˈɯz"),
            ("almaq", "aɫmˈax"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress_exceptions() {
        for (w, p) in [
            ("almaniya", "aɫmˈanija"), ("ekologiyanın", "ekoɫˈoɟijanɯn"), ("məmmədova", "mæmmˈædova"), ("istəmir", "istˈæmiɾ"), ("yazıram", "jazɯɾˈam"), ("almancaya", "aɫmandʒajˈa"), ("almanca", "aɫmˈandʒa"),
            ("harada", "hˈaɾada"), ("fransada", "fɾˈansada"), ("yoxdur", "jˈoxduɾ"), ("tezliklə", "tezlˈiçlæ"), ("balıqçı", "baɫɯxtʃˈɯ"), ("bank", "bˈaŋk"), ("nöqtə", "nœɡtˈæ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "sıfır"), (10, "on"), (21, "iyirmi bir"), (100, "yüz"), (1000, "min"), (2024, "iki min iyirmi dörd")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
