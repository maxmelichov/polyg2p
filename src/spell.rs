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
        Lang::Es | Lang::EsLa => Some(&ES),
        Lang::It => Some(&IT),
        Lang::De => Some(&DE),
        Lang::En | Lang::Ru => None,
        Lang::EnGb | Lang::EnAu | Lang::EnNz | Lang::EnIn | Lang::EnSc | Lang::EnIe | Lang::EnCa => None,
        Lang::Fr => fr::LETTERS,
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
        Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue => None,
        Lang::Rules(i) => crate::ruleset::entry(i).rules().letters,
    }
}

const V: &str = "aeiouɛɔɪʊʏyø";

/// Is `w` an acronym to spell out? (all caps, 2–5 letters, not pronounceable as a word)
pub fn is_acronym(w: &str) -> bool {
    if !w.chars().find(|&c| crate::chars::letter(c)).is_some_and(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let letters: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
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

/// Acronyms that could be read as words but are said letter by letter, per language (the capitals SAD are no word, OMS is not `om`).
/// de: Duden ([uːʔɛsˈʔaː], [aːʔoːˈkaː], [iːʔoːˈkaː]); fr: Wiktionnaire (OMS o.ɛm.ɛs, OCDE ɔ.se.de.ø, IRM i.ɛ.ʁɛm ...); es: Fundéu
/// (las ONG, /las oenejés/); pt: Wiktionary (OMS, Brazil), ONG in Portugal: Ciberdúvidas after the dictionary of the Academia das Ciências (the
/// manual of the Brazilian Senate has the word "ongue"); it: Olivetti (dizionario-italiano.it); ca: ésAdir; ro: DOOM 3 [omese], [oenge], [imeme]; cs, da: the Czech and the Danish Wiktionary; hr: pravopis.hr, "Pokrate".
fn said_by_letter(w: &str, lang: Lang) -> bool {
    let list: &[&str] = match lang {
        Lang::De => &["USA", "AOK", "IOK"],
        Lang::Fr => &["OMS", "ONG", "OCDE", "IRM", "ENS", "ISS", "ARN", "UMP", "AOC", "IUT", "AMP"],
        Lang::Es | Lang::EsLa => &["ONG"],
        Lang::Pt | Lang::PtPt if crate::pt::is_european() => &["OMS", "ONG"],
        Lang::Pt => &["OMS"],
        Lang::It => &["OMS", "ONG"],
        Lang::Ca => &["ONG"],
        Lang::Ro => &["OMS", "ONG", "IMM"],
        Lang::Cs | Lang::Da => &["USA"],
        Lang::Hr | Lang::Bs | Lang::Sr => &["SAD"],
        _ => &[],
    };
    list.contains(&w)
}

/// Acronyms with a reading of their own, neither the word the letters make nor all their names. it: Olivetti, dizionario-italiano.it;
/// ca: ésAdir (OMS); ro: DOOM 3 ([oenge], [pisi], [sivi]).
fn fixed(w: &str, lang: Lang) -> Option<&'static str> {
    Some(match (lang, w) {
        (Lang::It, "INPS") => "ˈinps",
        (Lang::It, "CISL") => "ʧˈizl",
        (Lang::It, "ASL") => "ˈazl",
        (Lang::It, "CGIL") => "ʧˌiʤˌiˈɛlle",
        (Lang::It, "INAIL") => "ˈinail",
        (Lang::It, "FIAT") => "fˈiat",
        (Lang::It, "ISEE") => "izˈɛe",
        (Lang::Ca, "OMS") => "ˈɔms",
        (Lang::Ro, "ONG") => "ˌoˌenʤˈe",
        (Lang::Ro, "PC") => "pˌisˈi",
        (Lang::Ro, "CV") => "sˌivˈi",
        _ => return None,
    })
}

/// Is `w` spelled out in `lang`, or read as `fixed` says?
pub fn is_spelled(w: &str, lang: Lang) -> bool {
    is_acronym(w) || said_by_letter(w, lang) || fixed(w, lang).is_some() || lang == Lang::Az && az::is_spelled(w)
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
    "ds", "lf", "rf", "rb", "rp", "ct", "pt", "ft", "mb", "lp", "lb", "nf", "ms", "cs", "ns", "gs", "bs",
];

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
    let letters: Vec<char> = w.chars().collect();
    let n = letters.len();
    if !(2..=5).contains(&n) {
        return None;
    }
    if matches!(lang, Lang::Bg | Lang::Mk | Lang::Sr | Lang::Bs) {
        let listed = match lang {
            // lexicalized with full letter names (Wikipedia, Macedonian phonology)
            Lang::Mk if w == "СССР" => return Some("е́с е́с е́с е́р".into()),
            Lang::Mk if w == "МТ" => return Some("е́м те́".into()),
            Lang::Bg => matches!(w, "ЕС" | "ВМРО"),
            Lang::Mk => matches!(w, "ЕУ" | "ВМРО" | "ОН" | "ООН"),
            // НСА like NSA in Latin letters
            _ => matches!(w, "ЕУ" | "УН" | "САД" | "ОУН" | "НСА"),
        };
        if !listed && letters.iter().any(|c| "АЕИОУЪЮЯ".contains(*c)) {
            return None;
        }
        return Some(letters.iter().map(|&c| balkan_letter(c, lang)).collect::<Option<Vec<_>>>()?.join(" "));
    }
    // be: only the vowelless ones (СССР); ЗША is a word [ʂːa] (Wiktionary)
    if lang == Lang::Be {
        return letters.iter().map(|&c| be_letter(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    }
    if lang == Lang::Hy {
        return armenian_acronym(&letters, shouted);
    }
    // kk: the names have ы, к г are кі гі: ЖШС жы-шы-сы, ҚҚС қы-қы-сы; one with a vowel (БАҚ, СІМ) is a word
    // (resmihat.kz, "Қысқартылған сөздерді қолдану"). ХХ is a Roman numeral.
    if lang == Lang::Kk {
        if letters.iter().any(|c| "АӘЕЁИІОӨУҰҮЫЭЮЯЬЪ".contains(*c)) || letters.iter().all(|&c| c == 'Х') {
            return None;
        }
        return Some(letters.iter().map(|c| format!("{}{}", c.to_lowercase(), if "КГ".contains(*c) { 'і' } else { 'ы' })).collect::<Vec<_>>().join(" "));
    }
    // mn: the vowelless ones (ХХК, ДНБ) by the names of the letters; the others stay words
    if lang == Lang::Mn {
        if letters.iter().all(|&c| c == 'Х') {
            return None;
        }
        return letters.iter().map(|&c| be_letter(c)).collect::<Option<Vec<_>>>().map(|v| v.join(" "));
    }
    let vowels = if uk { "АЕЄИІЇОУЮЯ" } else { "АЕЁИОУЫЭЮЯ" };
    let vowel = |c: &char| vowels.contains(*c);
    let names: Vec<&str> = letters.iter().map(|&c| cyrillic_letter(c, uk)).collect::<Option<_>>()?;
    let cluster = |s: &[char]| s.iter().all(|c| !vowel(c));
    // a vowelless token (СССР, КГБ, ФСБ, ВВП, РФ) is an acronym; the few vowelled ones read letter by letter are listed
    // (США, ЕС); every other token with a vowel (СМИ, СПИД, МКАД, БРИКС, МГИМО, ООН, ЗМІ) is a word the engine reads
    if !uk && w == "США" {
        return Some("сэ шэ а".into());
    }
    if cluster(&letters) || (!uk && matches!(w, "США" | "ЕС")) {
        return Some(names.join(" "));
    }
    let _ = shouted;
    None
}

/// Eastern Armenian capitals read letter by letter, a consonant with ը: ԱՄՆ ամընը, ԽՍՀՄ խըսըհըմ (Y. Avetisyan, YSU Bulletin, Philology 2016/3),
/// ԵՊՀ եպըհը, ԵՄ եմը, ԱԱԿ աակը. `None` for one that reads as a word (ՄԱԿ, ՆԱՏՕ) or ends like one (ԵՐԲ).
fn armenian_acronym(l: &[char], shouted: bool) -> Option<String> {
    let vowel = |k: usize| l.get(k).is_some_and(|c| "ԱԵԷԸԻՈՒՕ".contains(*c));
    let n = l.len();
    if !l.iter().all(|c| ('Ա'..='Ֆ').contains(c)) {
        return None;
    }
    let vowelless = !(0..n).any(vowel);
    let cluster = !vowel(n - 1) && !vowel(n - 2) && !"ՐՆՂՅՎ".contains(l[n - 2]);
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
    let sr = matches!(lang, Lang::Sr | Lang::Bs);
    // the Macedonian consonants are named with a schwa: ДДВ дъ дъ въ, ОН о нъ (Wiktionary)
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
        'К' => "ка", 'Л' => if uk { "ел" } else { "эль" }, 'М' => if uk { "ем" } else { "эм" }, 'Н' => if uk { "ен" } else { "эн" },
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
    // an acronym starts with two capitals
    let capital = |c: char| matches!(c, '\u{0400}'..='\u{042F}') || c > '\u{045F}' && c.is_uppercase();
    let mut before = false;
    if !text.chars().any(|c| std::mem::replace(&mut before, capital(c)) && before) {
        return text.into();
    }
    let shouted = !text.chars().any(|c| c.is_lowercase());
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphabetic() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let st = i;
        while i < chars.len() && chars[i].is_alphabetic() {
            i += 1;
        }
        let w: String = chars[st..i].iter().collect();
        let joined = |k: Option<&char>| k.is_some_and(|c| matches!(c, '-' | '\'' | '’' | '‐' | '_'));
        // СБУ-шник is left alone, a case ending after the hyphen (НПВС-ом, МВР-то) is not
        let ending = lang != Lang::Ru && chars.get(i) == Some(&'-') && {
            let n = chars[i + 1..].iter().take_while(|c| c.is_alphabetic()).count();
            (1..=3).contains(&n) && chars[i + 1..i + 1 + n].iter().all(|c| c.is_lowercase()) && !joined(chars.get(i + 1 + n))
        };
        let spelled = if w.chars().all(|c| c.is_uppercase()) && !joined(st.checked_sub(1).and_then(|k| chars.get(k))) && (ending || !joined(chars.get(i))) {
            cyrillic_acronym(&w, lang, shouted)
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
            ("ՄԱԿ", Hy, None), ("ՆԱՏՕ", Hy, None), ("ԵՐԲ", Hy, None),
        ] {
            assert_eq!(super::cyrillic_acronym(w, l, false).as_deref(), p, "{w}");
        }
    }
}
