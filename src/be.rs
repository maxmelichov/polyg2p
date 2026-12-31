//! Belarusian grapheme-to-phoneme: Cyrillic script (the official `narkamaŭka` orthography) to IPA.
//!
//! Belarusian spelling is phonemic: *akanne* and *jakanne* are written (вада́ / во́ды, зямля́ / зе́млі), so an unstressed
//! о е э that is still written (`экра́н`, `рэстара́н`) keeps its vowel. What the spelling does not give is the
//! stress. It comes from, in order: an explicit mark (U+0301 over the vowel), `ё`, the table of frequent words here, and a
//! character n-gram classifier (`stress_ngram.rs`, `data/be_stress.bin`, converted from the MIT-licensed silero-stress
//! model, see NOTICE).
//!
//! What the module does: soft consonants before е ё ю я і ь (`ʲ`), the hard `ж ч ш ц р`, `дз`/`дж`
//! as affricates and the *dzekanne*/*cekanne* (`д` `т` before a soft vowel are `dzʲ` `tsʲ`: `дзень`
//! dzʲˈɛnʲ, `цябе`), `г` `ɣ` and `ґ` `ɡ`, `л` `ɫ`, `ў` `w`, stressed `і` word-initially `ji`, iotation of
//! `е ё ю я` after a vowel / `ь` / apostrophe / word-initially, regressive voicing assimilation in
//! obstruent clusters (в does not trigger it) and word-final devoicing, doubled soft consonants as geminates (`жыццё`).
//!
//! Notation is the broad Wiktionary one (`a ɛ i ɨ o u`, `ɣ x ɫ`, `ʐ ʂ`, `dz tʂ`...), not espeak-ng's:
//! espeak's `be` voice ships without its dictionary ("Full dictionary is not installed") and writes `ɑ`
//! and a retroflex `ɭ`.

use std::sync::OnceLock;

use crate::stress_ngram::NgramStress;
use crate::Out;

static STRESS: OnceLock<Option<NgramStress>> = OnceLock::new();

/// Stressed vowel (index among the vowels) of a lower-case word of two or more vowels without a mark.
fn stress(letters: &[char], vowels: &[usize]) -> usize {
    let nv = vowels.len();
    let w: String = letters.iter().collect();
    // ё is stressed; in a compound with two the last one carries the main stress. Only радыё and its compounds have it unstressed
    if let Some(k) = vowels.iter().rposition(|&i| letters[i] == 'ё').filter(|_| !w.starts_with("радыё")) {
        return k;
    }
    // пяці́дзесяці, васьмю́дзесяццю: the oblique tens; шасцю́
    if nv == 5 && (w.ends_with("дзесяці") || w.ends_with("дзесяццю")) || w == "шасцю" {
        return 1;
    }
    // пяцьдзеся́т, шасцідзеся́ты
    if !w.starts_with("восем") && ["дзесят", "дзесяты", "дзесятых", "дзесятыя", "дзесятая", "дзесятага", "дзесятым"].iter().any(|e| w.ends_with(e)) && nv > 2 {
        let tail = w[w.rfind("дзесят").unwrap_or(0)..].chars().filter(|&c| is_vowel(c)).count();
        return nv - tail + 1;
    }
    // о is written only where it is stressed; compounds and what is said of the first part (што-, фота-) keep theirs
    let mut o = (0..nv).filter(|&k| letters[vowels[k]] == 'о');
    if let (Some(k), None) = (o.next(), o.next()) {
        if nv <= 3 && !w.starts_with("што") && !w.starts_with("фота") {
            return k;
        }
    }
    if let Ok(i) = STRESS_TABLE.binary_search_by(|(x, _)| (*x).cmp(w.as_str())) {
        return (STRESS_TABLE[i].1 as usize).min(nv - 1);
    }
    let Some(net) = STRESS.get_or_init(|| NgramStress::from_static(include_bytes!("../data/be_stress.bin"))) else {
        return nv - 1;
    };
    // the table writes the apostrophe as ’; a word after a vowel starts with ў for у (ўдваіх = удваіх)
    let t: String = letters.iter().map(|&c| if c == '\'' { '’' } else { c }).collect();
    if let Some(rest) = t.strip_prefix('ў') {
        return net.predict(&format!("у{rest}"), nv + 1).saturating_sub(1);
    }
    net.predict(&t, nv)
}

/// Frequent words the classifier gets wrong, and the usual reading of homographs: stressed vowel counted from 0 (sorted).
const STRESS_TABLE: &[(&str, u8)] = &[
    ("абмяркоўвалі", 2), ("абмяркоўваць", 2), ("абраза", 2), ("абразамі", 2), ("абразы", 2), ("адгукнуўся", 2),
    ("аддалі", 2), ("адзінаццатай", 2), ("аднаўляецца", 2), ("азіраючыся", 2), ("акрамя", 2), ("ангельскага", 1),
    ("ангельскае", 1), ("ангельскай", 1), ("ангельскаму", 1), ("ангельская", 1), ("ангельску", 1), ("ангельскую", 1),
    ("ангельскі", 1), ("ангельскім", 1), ("ангельскімі", 1), ("ангельскіх", 1), ("ангельскія", 1), ("атрымана", 1),
    ("атрыманага", 1), ("атрыманае", 1), ("атрыманай", 1), ("атрыманаму", 1), ("атрыманая", 1), ("атрыманую", 1),
    ("атрыманы", 1), ("атрыманым", 1), ("атрыманымі", 1), ("атрыманых", 1), ("атрыманыя", 1), ("аўдыторыю", 2),
    ("аўдыторыя", 2), ("аўдыторыі", 2), ("аўтарытарнага", 3), ("аўтарытарнае", 3), ("аўтарытарнай", 3),
    ("аўтарытарнаму", 3), ("аўтарытарная", 3), ("аўтарытарную", 3), ("аўтарытарны", 3), ("аўтарытарным", 3),
    ("аўтарытарнымі", 3), ("аўтарытарных", 3), ("аўтарытарныя", 3), ("аўтарытэт", 3), ("аўтарытэтам", 3), ("бабушка", 0),
    ("бабушкай", 0), ("бабушкам", 0), ("бабушкамі", 0), ("бабушках", 0), ("бабушку", 0), ("бабушкі", 0), ("баках", 1),
    ("баіцеся", 2), ("брала", 0), ("будаўніка", 3), ("будаўнікоў", 3), ("будаўнікі", 3), ("буква", 0), ("буквай", 0),
    ("буквам", 0), ("буквамі", 0), ("буквах", 0), ("букву", 0), ("буквы", 0), ("бюлетэні", 2), ("бялізны", 1),
    ("бібліятэцы", 3), ("васемнаццаць", 2), ("васямнаццаць", 2), ("вельмі", 0), ("вера", 0), ("вучняў", 0), ("вучыцца", 0),
    ("вучыць", 0), ("вывучаць", 2), ("выганяць", 2), ("вызначацца", 2), ("выклікала", 0), ("выкліканая", 0), ("выява", 1),
    ("выявай", 1), ("выявамі", 1), ("выявах", 1), ("выяве", 1), ("выяву", 1), ("выявы", 1), ("віскі", 0), ("газа", 1),
    ("гайка", 0), ("гайкай", 0), ("гайкам", 0), ("гайкамі", 0), ("гайках", 0), ("гайку", 0), ("гайкі", 0), ("галаву", 2),
    ("галстук", 0), ("галстука", 0), ("галстукам", 0), ("галстукамі", 0), ("галстуках", 0), ("галстукаў", 0),
    ("галстуку", 0), ("галстукі", 0), ("гарыць", 1), ("грубыя", 0), ("грудку", 1), ("губа", 1), ("губамі", 1), ("губе", 1),
    ("губу", 1), ("гудзіць", 1), ("гульні", 1), ("гурту", 0), ("гурце", 0), ("дабіўся", 1), ("дадалі", 2),
    ("дамаўляцца", 2), ("даўней", 1), ("дзецьмі", 0), ("дзякавала", 0), ("дзякавалі", 0), ("дзякаваць", 0), ("дзякаваў", 0),
    ("дзякаваўшы", 0), ("душу", 1), ("ежу", 0), ("еўрапейцы", 2), ("жалю", 0), ("жывучы", 2), ("загадаў", 2), ("займаў", 1),
    ("занялі", 2), ("запытаў", 2), ("засыпалі", 2), ("звычаем", 0), ("звычай", 0), ("звычаю", 0), ("звычая", 0),
    ("звычаям", 0), ("звычаямі", 0), ("звычаях", 0), ("звычаяў", 0), ("звычаі", 0), ("звязаў", 1), ("здараліся", 1),
    ("зменіцца", 0), ("зменіць", 0), ("знялі", 1), ("зрабіцца", 1), ("зіму", 1), ("ката", 1), ("катамі", 1), ("каша", 0),
    ("кашай", 0), ("кашу", 0), ("кашы", 0), ("каўбасу", 2), ("каўбасы", 2), ("кладзе", 1), ("кніжцы", 0), ("крануў", 1),
    ("крыжа", 0), ("крыху", 1), ("кухар", 0), ("кухара", 0), ("кухарам", 0), ("кухарамі", 0), ("кухарах", 0),
    ("кухараў", 0), ("кухару", 0), ("кухары", 0), ("кідае", 0), ("кідаем", 0), ("кідаеш", 0), ("кідала", 0), ("кідалі", 0),
    ("кідаць", 0), ("кідаю", 0), ("кідаюць", 0), ("кідаў", 0), ("кіраўніка", 3), ("кіраўнікам", 3), ("кіраўнікамі", 3),
    ("кіраўніком", 3), ("кіраўнікоў", 3), ("кіраўніку", 3), ("кіраўнікі", 3), ("ласкава", 1), ("ласкавага", 1),
    ("ласкавае", 1), ("ласкавай", 1), ("ласкаваму", 1), ("ласкавая", 1), ("ласкавую", 1), ("ласкавы", 1), ("ласкавым", 1),
    ("ласкавымі", 1), ("ласкавых", 1), ("ласкавыя", 1), ("лаўрэат", 2), ("любіць", 0), ("людская", 1), ("людскога", 1),
    ("людское", 1), ("людской", 1), ("людскому", 1), ("людскую", 1), ("людскі", 1), ("людскім", 1), ("людскімі", 1),
    ("людскіх", 1), ("людскія", 1), ("ляжыць", 1), ("ліса", 1), ("ліхтар", 1), ("лічыцца", 0), ("лічыць", 0), ("малі", 0),
    ("мая", 1), ("маі", 1), ("месціцца", 0), ("мудрага", 0), ("мудрае", 0), ("мудрай", 0), ("мудраму", 0), ("мудрая", 0),
    ("мудрую", 0), ("мудры", 0), ("мудрым", 0), ("мудрымі", 0), ("мудрых", 0), ("мудрыя", 0), ("музыкі", 1), ("муляр", 0),
    ("муляра", 0), ("мулярам", 0), ("мулярамі", 0), ("мулярах", 0), ("муляраў", 0), ("муляру", 0), ("муляры", 0),
    ("наблізіцца", 1), ("наважыўся", 1), ("навіна", 2), ("навінкі", 1), ("навіны", 2), ("накіраваўся", 3), ("наплыву", 1),
    ("недзе", 0), ("некага", 0), ("нечым", 0), ("ніякі", 1), ("паважаць", 2), ("пагодзіцца", 1), ("падаліся", 2),
    ("падаючы", 3), ("падпарадкоўвацца", 3), ("падумаў", 1), ("паліца", 1), ("паліцай", 1), ("паліцам", 1), ("паліцамі", 1),
    ("паліцах", 1), ("паліцу", 1), ("паліцы", 1), ("палічылі", 2), ("памятае", 2), ("памятаем", 2), ("памятаеш", 2),
    ("памятала", 2), ("памяталі", 2), ("памятаць", 2), ("памятаю", 2), ("памятаюць", 2), ("памятаў", 2), ("папытаў", 1),
    ("пацвердзілі", 1), ("пацярпелі", 2), ("паўгадзіны", 2), ("паўплываў", 2), ("паўстае", 2), ("паўтары", 2),
    ("паўтарылася", 2), ("паўтарыцца", 2), ("паўфінал", 2), ("плылі", 1), ("права", 0), ("правага", 0), ("правае", 0),
    ("правай", 0), ("праваму", 0), ("правая", 0), ("правую", 0), ("правы", 0), ("правым", 0), ("правымі", 0), ("правых", 0),
    ("правыя", 0), ("правялі", 2), ("правільней", 2), ("працаўнікоў", 3), ("працаўнікі", 3), ("прыбіраюць", 2),
    ("прызнаецца", 2), ("прызнаюся", 2), ("прыкладна", 1), ("прыме", 0), ("прымус", 1), ("прыяцелем", 0), ("прыяцель", 0),
    ("прыяцелю", 0), ("прыяцеля", 0), ("прыяцелям", 0), ("прыяцелямі", 0), ("прыяцелях", 0), ("прыяцеляў", 0),
    ("прыяцелі", 0), ("псеўданім", 2), ("пусціць", 0), ("пішыце", 1), ("рагамі", 1), ("радавала", 0), ("радавалася", 0),
    ("радавалі", 0), ("радаваліся", 0), ("радавацца", 0), ("радаваць", 0), ("радаваў", 0), ("радаваўся", 0), ("радыё", 0),
    ("развіцці", 2), ("разыходзіцца", 2), ("раса", 1), ("ружы", 0), ("рыкае", 0), ("рыкала", 0), ("рыкалі", 0),
    ("рыкаць", 0), ("рыкаюць", 0), ("рыкаў", 0), ("рэалізацыі", 3), ("рэстаўраваць", 3), ("сава", 1), ("садавіна", 3),
    ("садавіны", 3), ("самая", 2), ("саме", 1), ("самую", 1), ("своеасаблівы", 4), ("своеасаблівым", 4), ("свіран", 0),
    ("складзе", 0), ("слабая", 1), ("слабы", 1), ("сляды", 1), ("стале", 1), ("стараўся", 1), ("старую", 1),
    ("стратэгічна", 2), ("стратэгічнага", 2), ("стратэгічнае", 2), ("стратэгічнай", 2), ("стратэгічнаму", 2),
    ("стратэгічная", 2), ("стратэгічную", 2), ("стратэгічны", 2), ("стратэгічным", 2), ("стратэгічнымі", 2),
    ("стратэгічных", 2), ("стратэгічныя", 2), ("страціла", 0), ("суддзя", 1), ("сумнеў", 1), ("сырыя", 1), ("сівая", 1),
    ("сівы", 1), ("сівымі", 1), ("тваі", 1), ("траціна", 1), ("траціў", 0), ("удава", 2), ("узялі", 2), ("украінскую", 2),
    ("універсітэт", 4), ("універсітэце", 4), ("уражанне", 1), ("уражаннем", 1), ("уражанню", 1), ("уражання", 1),
    ("уражанням", 1), ("уражаннямі", 1), ("уражаннях", 1), ("уражанняў", 1), ("уражанні", 1), ("успамінаць", 3),
    ("успамінаў", 3), ("факта", 0), ("хвалю", 0), ("хлусні", 1), ("цені", 0), ("цэніць", 0), ("цяжэй", 1), ("цікавей", 2),
    ("цікавейшы", 2), ("чыгунка", 1), ("чыгункай", 1), ("чыгунку", 1), ("чыгункі", 1), ("штурхала", 1), ("штурхалі", 1),
    ("штурхаць", 1), ("штурхаў", 1), ("шчырую", 0), ("экалагічныя", 3), ("экіпаж", 2), ("ідучы", 2), ("ініцыятарам", 3),
];

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "коска";
pub const LETTERS: Option<&[&str; 26]> = None;

fn is_vowel(c: char) -> bool {
    matches!(c, 'а' | 'о' | 'у' | 'ы' | 'э' | 'е' | 'ё' | 'ю' | 'я' | 'і')
}

fn is_soft_vowel(c: char) -> bool {
    matches!(c, 'е' | 'ё' | 'ю' | 'я' | 'і' | 'ь')
}

#[derive(Clone, Debug)]
struct Seg {
    p: &'static str,
    vowel: bool,
    voiced: bool,
    obstruent: bool,
}

fn voice_pair(p: &str) -> Option<(&'static str, &'static str)> {
    // (voiced, voiceless)
    Some(match p {
        "b" | "p" => ("b", "p"),
        "d" | "t" => ("d", "t"),
        "ɡ" | "k" => ("ɡ", "k"),
        "ɣ" | "x" => ("ɣ", "x"),
        "z" | "s" => ("z", "s"),
        "ʐ" | "ʂ" => ("ʐ", "ʂ"),
        "v" | "f" => ("v", "f"),
        "dz" | "ts" => ("dz", "ts"),
        "dʐ" | "tʂ" => ("dʐ", "tʂ"),
        _ => return None,
    })
}

/// The soft counterpart of a hard consonant.
fn softened(p: &str) -> &'static str {
    const SOFT: [&str; 21] = [
        "bʲ", "pʲ", "dʲ", "tʲ", "ɡʲ", "kʲ", "ɣʲ", "xʲ", "zʲ", "sʲ", "ʐʲ", "ʂʲ", "vʲ", "fʲ", "dzʲ", "tsʲ", "dʐʲ", "tʂʲ", "nʲ", "lʲ", "rʲ",
    ];
    SOFT.into_iter().find(|s| s.strip_suffix('ʲ') == Some(p)).unwrap_or("")
}

/// `г` is the stop `ɡ` in a short list of borrowed roots (standard since the 2008 orthography allows writing `ґ` there) and
/// in the root clusters зг, джг (мазгі, бразгаць, джгаць), but not after the prefixes з- раз- без- уз-.
fn plosive_g(c: &[char], i: usize) -> bool {
    const ROOTS: &[&str] = &["ганак", "ганк", "гузік", "гвалт", "гонт", "агрэст", "швагер", "швагр", "гарсэт", "гірсав", "цугл", "гергет"];
    let at = |r: &str| {
        let g = r.chars().position(|x| x == 'г').unwrap_or(0);
        i >= g && r.chars().enumerate().all(|(k, x)| c.get(i - g + k) == Some(&x)) && (g > 0 || i == 0 || r.starts_with("гвал") || r.starts_with("гуз"))
    };
    if ROOTS.iter().any(|r| at(r)) {
        return true;
    }
    let before: String = c[..i].iter().collect();
    before.ends_with("дж") || ["маз", "браз", "брыз", "ляз", "воз", "вэдз", "дроз", "муз", "роз"].iter().any(|r| before.ends_with(r) && !matches!(before.as_str(), "роз" | "воз"))
}

/// Prepositions, conjunctions and particles of one vowel read without stress.
const CLITICS: &[&str] = &[
    "і", "й", "а", "у", "ў", "не", "ні", "на", "за", "да", "па", "ад", "аб", "пад", "над", "без", "праз", "для", "пры", "ля", "к",
    "бы", "б", "ж", "жа", "ці", "бо", "каб", "дык", "ды", "са", "са", "ва", "з", "па",
];

/// Second parts of hyphenated words that lean on the first (хто-небудзь, усё-такі, як-та).
const ENCLITIC_PARTS: &[&str] = &["небудзь", "такі", "та", "то", "ка", "б", "ж"];

pub fn word(lw: &str) -> String {
    if lw.contains('-') {
        let parts: Vec<&str> = lw.split('-').filter(|p| !p.is_empty()).collect();
        let mut out = String::new();
        for (i, p) in parts.iter().enumerate() {
            let ph = word(p);
            if i > 0 && ENCLITIC_PARTS.contains(p) { out.extend(ph.chars().filter(|&c| c != 'ˈ')) } else { out.push_str(&ph) }
        }
        return out;
    }
    let mut letters: Vec<char> = vec![];
    // explicit stress: U+0301 after a vowel
    let mut marked: Option<usize> = None;
    for ch in lw.chars().flat_map(|c| c.to_lowercase()) {
        if ch == '\u{301}' {
            marked = letters.len().checked_sub(1);
            continue;
        }
        // (и щ ъ are Russian letters, for a Russian word in the text)
        letters.push(match ch {
            '’' | 'ʼ' => '\'',
            'и' => 'і',
            _ => ch,
        });
    }
    let vowel_idx: Vec<usize> = letters.iter().enumerate().filter(|(_, x)| is_vowel(**x)).map(|(i, _)| i).collect();
    let nv = vowel_idx.len();
    let stressed_letter = match marked {
        Some(m) if is_vowel(letters[m]) => Some(m),
        _ if nv == 0 => None,
        _ if nv == 1 => Some(vowel_idx[0]).filter(|_| !CLITICS.contains(&lw)),
        _ => Some(vowel_idx[stress(&letters, &vowel_idx)]),
    };
    let n = letters.len();
    let mut segs: Vec<Seg> = vec![];
    let mut i = 0;
    let cons = |p: &'static str, v: bool| Seg { p, vowel: false, voiced: v, obstruent: true };
    let sonor = |p: &'static str| Seg { p, vowel: false, voiced: true, obstruent: false };
    while i < n {
        let ch = letters[i];
        let next = letters.get(i + 1).copied();
        let soft = next.is_some_and(is_soft_vowel);
        let prev_vowel_like = i == 0 || matches!(letters[i - 1], 'ь' | '\'' | '-' | 'ў') || is_vowel(letters[i - 1]);
        let stressed = Some(i) == stressed_letter;
        match ch {
            'д' if next == Some('з') => {
                // дз digraph (not before ь/я...: still an affricate); soft when a soft vowel follows
                let s2 = letters.get(i + 2).copied().is_some_and(is_soft_vowel);
                segs.push(cons(if s2 { "dzʲ" } else { "dz" }, true));
                i += 2;
                continue;
            }
            'д' if next == Some('ж') => {
                segs.push(cons("dʐ", true));
                i += 2;
                continue;
            }
            'д' if soft && next != Some('ь') => segs.push(cons("dzʲ", true)),
            'т' if soft && next != Some('ь') => segs.push(cons("tsʲ", false)),
            'б' => segs.push(cons(if soft { "bʲ" } else { "b" }, true)),
            'в' => segs.push(Seg { p: if soft { "vʲ" } else { "v" }, vowel: false, voiced: true, obstruent: true }),
            'г' if plosive_g(&letters, i) => segs.push(cons(if soft { "ɡʲ" } else { "ɡ" }, true)),
            'г' => segs.push(cons(if soft { "ɣʲ" } else { "ɣ" }, true)),
            'ґ' => segs.push(cons(if soft { "ɡʲ" } else { "ɡ" }, true)),
            'д' => segs.push(cons(if soft { "dʲ" } else { "d" }, true)),
            'ж' => segs.push(cons("ʐ", true)),
            'з' => segs.push(cons(if soft { "zʲ" } else { "z" }, true)),
            'й' => segs.push(sonor("j")),
            'к' => segs.push(cons(if soft { "kʲ" } else { "k" }, false)),
            'л' => segs.push(sonor(if soft { "lʲ" } else { "ɫ" })),
            'м' => segs.push(sonor(if soft { "mʲ" } else { "m" })),
            'н' => segs.push(sonor(if soft { "nʲ" } else { "n" })),
            'п' => segs.push(cons(if soft { "pʲ" } else { "p" }, false)),
            'р' => segs.push(sonor(if soft { "rʲ" } else { "r" })),
            'с' => segs.push(cons(if soft { "sʲ" } else { "s" }, false)),
            'т' => segs.push(cons(if soft { "tʲ" } else { "t" }, false)),
            'ф' => segs.push(cons(if soft { "fʲ" } else { "f" }, false)),
            'х' => segs.push(cons(if soft { "xʲ" } else { "x" }, false)),
            'ц' => segs.push(cons(if soft { "tsʲ" } else { "ts" }, false)),
            'ч' => segs.push(cons("tʂ", false)),
            'ш' => segs.push(cons("ʂ", false)),
            'щ' => {
                segs.push(cons("ʂ", false));
                segs.push(cons("tʂ", false));
            }
            'ў' => segs.push(sonor("w")),
            'ь' | 'ъ' | '\'' => {}
            'а' => segs.push(Seg { p: "a", vowel: true, voiced: true, obstruent: false }),
            'о' => segs.push(Seg { p: "o", vowel: true, voiced: true, obstruent: false }),
            'у' => segs.push(Seg { p: "u", vowel: true, voiced: true, obstruent: false }),
            'ы' => segs.push(Seg { p: "ɨ", vowel: true, voiced: true, obstruent: false }),
            'э' => segs.push(Seg { p: "ɛ", vowel: true, voiced: true, obstruent: false }),
            'і' => {
                if (i == 0 && stressed && nv > 0) || (i > 0 && (is_vowel(letters[i - 1]) || letters[i - 1] == '\'')) {
                    segs.push(sonor("j"));
                }
                segs.push(Seg { p: "i", vowel: true, voiced: true, obstruent: false })
            }
            'е' | 'ё' | 'ю' | 'я' => {
                // iotated after a vowel, ь, apostrophe, or word-initially; otherwise the vowel only (the consonant is soft)
                if prev_vowel_like {
                    segs.push(sonor("j"));
                }
                let v = match ch {
                    'е' => "ɛ",
                    'ё' => "o",
                    'ю' => "u",
                    _ => "a",
                };
                segs.push(Seg { p: v, vowel: true, voiced: true, obstruent: false })
            }
            _ => {}
        }
        i += 1;
    }
    // voicing assimilation: an obstruent takes the voicing of the obstruent after it; final devoicing
    for k in (0..segs.len()).rev() {
        if !segs[k].obstruent {
            continue;
        }
        let trigger_voiced = match segs.get(k + 1) {
            None => Some(false),
            // в is not a trigger (абацтва abatstva, абвінавачванне abvʲinavatʂvanʲe)
            Some(nx) if nx.obstruent && !nx.p.starts_with('v') => Some(nx.voiced),
            _ => None,
        };
        if let (Some(v), Some((vd, vl))) = (trigger_voiced, voice_pair(segs[k].p.trim_end_matches('ʲ'))) {
            let soft = segs[k].p.ends_with('ʲ');
            let base = if v { vd } else { vl };
            segs[k].p = if soft { softened(base) } else { base };
            segs[k].voiced = v;
        }
    }
    // hushers before ц and the reflexive -ся give way to it: кніжцы knʲistsɨ, дачцэ datstsɛ, смяешся smʲajɛsʲsʲa
    for k in 0..segs.len().saturating_sub(1) {
        let nx = segs[k + 1].p;
        if matches!(nx, "ts" | "tsʲ") || (nx == "sʲ" && k + 3 == segs.len()) {
            let rep = match segs[k].p {
                "ʂ" => "s",
                "tʂ" => "ts",
                _ => continue,
            };
            segs[k].p = rep;
        }
    }
    // the t of -сцк- is silent (турысцкі turɨskʲi)
    let mut k = 1;
    while k + 1 < segs.len() {
        if segs[k].p == "ts" && segs[k - 1].p == "s" && segs[k + 1].p.starts_with('k') {
            segs.remove(k);
        }
        k += 1;
    }
    // з с before ж дж ш ч take their place (аб'язджае abjaʐdʐaje); з с ц н before a soft л н с з ц are soft
    // (абразлівы abrazʲlʲivɨ, адказнасць atkaznasʲtsʲ)
    // from the right, so that softness goes through a cluster (канцлер kanʲtsʲlʲer, ачарсцвелы atʂarsʲtsʲvʲelɨ)
    for k in (0..segs.len().saturating_sub(1)).rev() {
        let nx = segs[k + 1].p;
        let cur = segs[k].p;
        if matches!((cur, nx), ("ɫ", "lʲ") | ("d", "dzʲ")) {
            // лл ддз before a soft vowel: one long soft consonant (вяселле vʲasʲelʲːe, суддзя sudzʲːa)
            segs[k].p = nx.trim_end_matches('ʲ');
        } else if matches!(nx, "ʐ" | "dʐ" | "ʂ" | "tʂ") {
            if cur == "z" {
                segs[k].p = "ʐ";
            } else if cur == "s" {
                segs[k].p = "ʂ";
            }
        } else if ((matches!(nx, "lʲ" | "nʲ" | "sʲ" | "zʲ" | "tsʲ" | "dzʲ") && matches!(cur, "z" | "s" | "ts" | "dz" | "n"))
            || (matches!(nx, "vʲ" | "mʲ" | "pʲ" | "bʲ" | "fʲ") && matches!(cur, "z" | "s" | "ts" | "dz"))
            || (nx == "nʲ" && matches!(cur, "d" | "t")))
            && cur != nx.trim_end_matches('ʲ') {
            segs[k].p = softened(cur);
        }
    }
    // stress mark before the stressed vowel, geminate soft consonants written `Cʲː`
    let mut out = String::new();
    let mut vcount = 0;
    let stressed_v = stressed_letter.map(|l| vowel_idx.iter().position(|&x| x == l).unwrap_or(0));
    let mut prev: Option<&str> = None;
    for s in &segs {
        // a soft consonant after the same hard one is long: цц + ё -> tsʲː
        if let Some(pv) = prev {
            if !s.vowel && s.p.ends_with('ʲ') && s.p.trim_end_matches('ʲ') == pv {
                out.truncate(out.len() - pv.len());
                out.push_str(s.p);
                out.push('ː');
                prev = None;
                continue;
            }
        }
        if s.vowel {
            if Some(vcount) == stressed_v {
                out.push('ˈ');
            }
            vcount += 1;
        }
        out.push_str(s.p);
        prev = Some(s.p);
    }
    out
}

/// Prepositions that form one phonetic word with what follows: their last consonant is not word-final.
const PREPS_C: &[&str] = &["з", "без", "праз", "ад", "аб", "пад", "над", "перад", "цераз", "к"];

const PHONES: &[&str] = &[
    "dzʲ", "tsʲ", "dʐ", "tʂ", "dz", "ts", "bʲ", "pʲ", "vʲ", "fʲ", "mʲ", "zʲ", "sʲ", "nʲ", "lʲ", "rʲ", "ɣʲ", "xʲ", "kʲ", "ɡʲ", "dʲ", "tʲ",
];

fn first_phone(ph: &str) -> &str {
    let t = ph.trim_start_matches(['ˈ', 'ˌ']);
    PHONES.iter().copied().find(|p| t.starts_with(p)).unwrap_or_else(|| &t[..t.chars().next().map_or(0, char::len_utf8)])
}

/// Some(true) for a voiced obstruent that voices what precedes it (в does not), Some(false) for a voiceless one.
fn voicing(p: &str) -> Option<bool> {
    let b = p.trim_end_matches('ʲ');
    let (vd, _) = voice_pair(b)?;
    if b == "v" { None } else { Some(b == vd) }
}

/// The last obstruent of `ph` with the given voicing.
fn revoice(ph: &str, voiced: bool) -> String {
    let soft = ph.ends_with('ʲ');
    let t = ph.trim_end_matches('ʲ');
    for two in [true, false] {
        let Some((i, _)) = t.char_indices().rev().nth(if two { 1 } else { 0 }) else { continue };
        if let Some((vd, vl)) = voice_pair(&t[i..]) {
            return format!("{}{}{}", &t[..i], if voiced { vd } else { vl }, if soft { "ʲ" } else { "" });
        }
    }
    ph.to_string()
}

/// Verbs whose infinitive differs from the 3rd person only by the stress: (form, infinitive, finite).
const INF_PAIRS: &[(&str, &str, &str)] = &[
    ("лічыць", "лічы́ць", "лі́чыць"),
    ("лічыцца", "лічы́цца", "лі́чыцца"),
    ("вучыць", "вучы́ць", "ву́чыць"),
    ("вучыцца", "вучы́цца", "ву́чыцца"),
    ("цягнуць", "цягну́ць", "ця́гнуць"),
    ("хваліць", "хвалі́ць", "хва́ліць"),
    ("судзіць", "судзі́ць", "су́дзіць"),
    ("служыць", "служы́ць", "слу́жыць"),
    ("курыць", "куры́ць", "ку́рыць"),
    ("паліць", "палі́ць", "па́ліць"),
    ("варыць", "вары́ць", "ва́рыць"),
    ("плаціць", "плаці́ць", "пла́ціць"),
    ("душыць", "душы́ць", "ду́шыць"),
    ("гасіць", "гасі́ць", "га́сіць"),
];

/// Words that take an infinitive (stems, matched as a prefix).
const INF_GOVERN: &[&str] = &[
    "мог", "маг", "мож", "магчым", "немаг", "трэба", "патрэбн", "варта", "хац", "хоч", "хач", "буд", "пач", "люб", "пав", "мус",
    "спраб", "пасп", "прыйд", "вырашы", "пайш", "ідзе", "ідуць", "ісці", "пайс", "прымус", "дазв", "дапам", "стаў", "стал", "стаць", "прапан", "цяжка",
    "прынят", "прывык", "прызвыч", "дастатк", "змо", "дад", "здольн", "рашы", "права", "зручн", "лепш", "прапаноў", "аддаў", "аддал",
    "лёгка", "складана", "умее", "ўмее", "умець", "навучы", "працяг", "перастаў", "перастал", "належыць", "неабходна", "час", "каб", "нельга", "давай", "просіць", "планы", "збір", "жада",
];

/// лічыць, вучыцца and the like: the infinitive near a word that governs one, else the finite form. бацькі and бацькам: the
/// singular after a preposition or an attribute that shows it (ад ба́цькі, свайго́ ба́цькі, з ба́цькам), else the plural;
/// рукі: the genitive singular after a preposition or a feminine attribute (з рукі́, пра́вай рукі́), else ру́кі.
fn homographs(outs: &mut [Out]) {
    for k in 0..outs.len() {
        if !matches!(outs[k].src.as_str(), "бацькі" | "бацькам" | "рукі") && !INF_PAIRS.iter().any(|(x, ..)| *x == outs[k].src) {
            continue;
        }
        let w = outs[k].src.clone();
        let prev = if k > 0 && !outs[k - 1].pause_after { outs[k - 1].src.clone() } else { String::new() };
        let gen_prep = matches!(prev.as_str(), "ад" | "без" | "да" | "для" | "каля" | "ля" | "у" | "ў" | "пасля" | "з" | "са" | "замест" | "акрамя" | "вакол");
        let form = match w.as_str() {
            "бацькі" if gen_prep && prev != "з" || prev.ends_with("га") || prev.ends_with("го") => "ба́цькі",
            "бацькі" => "бацькі́",
            "бацькам" if matches!(prev.as_str(), "з" | "над" | "за" | "перад" | "быў" | "стаў" | "стаць" | "быць") || prev.ends_with("ім") || prev.ends_with("ым") => "ба́цькам",
            "бацькам" => "бацька́м",
            "рукі" if gen_prep || prev.ends_with("ой") || prev.ends_with("ай") || prev.ends_with("яй") => "рукі́",
            "рукі" => "ру́кі",
            _ => {
                let Some(&(_, inf, fin)) = INF_PAIRS.iter().find(|(x, ..)| *x == w) else { continue };
                let gov = |o: &Out| INF_GOVERN.iter().any(|g| o.src.starts_with(g));
                let before = outs[k.saturating_sub(4)..k].iter().rev().take_while(|o| !o.pause_after).any(gov);
                let after = !outs[k].pause_after && outs[k + 1..(k + 3).min(outs.len())].iter().any(|o| o.src.starts_with("маг") || o.src.starts_with("мож"));
                if before || after { inf } else { fin }
            }
        };
        outs[k].ph = word(form);
    }
}

/// Sentence pass: a preposition is one phonetic word with its host (з ма́май `z`, без хле́ба `bʲas`), не and без are
/// `nʲa` `bʲaz` before a stressed first syllable (не бы́ў), the conjunction і is `ɨ` after a hard consonant (брат і
/// сястра), a final obstruent is voiced before a voiced one (так ба́чны `taɡ bˈatʂnɨ`).
pub fn join(outs: &mut [Out]) {
    homographs(outs);
    for k in 0..outs.len().saturating_sub(1) {
        let (a, b) = outs.split_at_mut(k + 1);
        let (prev, cur) = (&mut a[k], &mut b[0]);
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() {
            continue;
        }
        let f = first_phone(&cur.ph);
        let prep = PREPS_C.contains(&prev.src.as_str());
        if matches!(prev.src.as_str(), "не" | "без") && cur.ph.find('ˈ').is_some_and(|i| !cur.ph[..i].contains(['a', 'o', 'u', 'ɛ', 'i', 'ɨ'])) {
            prev.ph = prev.ph.replace('ɛ', "a");
        }
        match voicing(f) {
            Some(v) if prep || v => prev.ph = revoice(&prev.ph, v),
            None if prep => prev.ph = revoice(&prev.ph, true),
            _ => {}
        }
        if prep && matches!(prev.src.as_str(), "з" | "без" | "праз" | "цераз") {
            let last = if matches!(f, "ʐ" | "dʐ") {
                "ʐ"
            } else if matches!(f, "ʂ" | "tʂ") {
                "ʂ"
            } else if matches!(f, "zʲ" | "dzʲ" | "nʲ" | "lʲ" | "mʲ" | "vʲ" | "bʲ") {
                "zʲ"
            } else if matches!(f, "sʲ" | "tsʲ" | "pʲ" | "fʲ") {
                "sʲ"
            } else {
                ""
            };
            if !last.is_empty() {
                prev.ph.pop();
                prev.ph.push_str(last);
            }
        }
        if cur.src == "і" && prev.ph.ends_with(['b', 'p', 'd', 't', 'z', 's', 'ʐ', 'ʂ', 'v', 'f', 'm', 'n', 'r', 'ɫ']) {
            cur.ph = "ɨ".into();
        }
    }
}

const ONES: [&str; 10] = ["нуль", "адзін", "два", "тры", "чатыры", "пяць", "шэсць", "сем", "восем", "дзевяць"];
const TEENS: [&str; 10] = ["дзесяць", "адзінаццаць", "дванаццаць", "трынаццаць", "чатырнаццаць", "пятнаццаць", "шаснаццаць", "сямнаццаць", "васямнаццаць", "дзевятнаццаць"];
const TENS: [&str; 10] = ["", "дзесяць", "дваццаць", "трыццаць", "сорак", "пяцьдзясят", "шэсцьдзясят", "семдзесят", "восемдзесят", "дзевяноста"];
const HUNDREDS: [&str; 10] = ["", "сто", "дзвесце", "трыста", "чатырыста", "пяцьсот", "шэсцьсот", "семсот", "восемсот", "дзевяцьсот"];

fn below_1000(n: u128, out: &mut Vec<String>, fem: bool) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        out.push(HUNDREDS[h].into());
    }
    if r >= 20 {
        out.push(TENS[(r / 10) as usize].into());
    }
    let u = if r >= 20 { r % 10 } else if r >= 10 { r - 10 } else { r } as usize;
    if (10..20).contains(&r) {
        out.push(TEENS[u].into());
    } else if u > 0 {
        out.push(if fem && u == 2 { "дзве".into() } else if fem && u == 1 { "адна".into() } else { ONES[u].to_string() });
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["нуль".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    let plural = |k: u128, one: &str, few: &str, many: &str| -> String {
        let (t, o) = (k % 100, k % 10);
        if (11..=14).contains(&t) { many } else if o == 1 { one } else if (2..=4).contains(&o) { few } else { many }.to_string()
    };
    for (v, one, few, many) in [
        (n / 1_000_000_000, "мільярд", "мільярды", "мільярдаў"),
        ((n / 1_000_000) % 1000, "мільён", "мільёны", "мільёнаў"),
    ] {
        if v > 0 {
            below_1000(v, &mut out, false);
            out.push(plural(v, one, few, many));
        }
    }
    let k = (n / 1000) % 1000;
    if k > 0 {
        below_1000(k, &mut out, true);
        out.push(plural(k, "тысяча", "тысячы", "тысяч"));
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out, false);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "працэнтаў",
        '$' => "долараў",
        '€' => "еўра",
        '£' => "фунтаў",
        '&' => "і",
        '+' => "плюс",
        '@' => "сабачка",
        '°' => "градусаў",
        '=' => "роўна",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn marked_stress() {
        for (w, p) in [
            ("мо́ва", "mˈova"),
            ("до́бры", "dˈobrɨ"),
            ("ве́тар", "vʲˈɛtar"),
            ("вада́", "vadˈa"),
            ("жыццё", "ʐɨtsʲːˈo"),
            ("Ігна́т", "iɣnˈat"),
            ("Іва́н", "ivˈan"),
            ("і́ншы", "jˈinʂɨ"),
            ("хата́", "xatˈa"),
            ("дзень", "dzʲˈɛnʲ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn stress() {
        // о is written only under stress; the table and the net give the rest
        for (w, p) in [
            ("добры", "dˈobrɨ"),
            ("вада", "vadˈa"),
            ("вельмі", "vʲˈɛlʲmʲi"),
            ("яго", "jaɣˈo"),
            ("беларусь", "bʲɛɫarˈusʲ"),
            ("дзяўчына", "dzʲawtʂˈɨna"),
            ("універсітэта", "unʲivʲɛrsʲitˈɛta"),
            ("ўдваіх", "wdvajˈix"),
            ("сям'я", "sʲamjˈa"),
            ("вялікі", "vʲalʲˈikʲi"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn clusters() {
        for (w, p) in [
            ("кніжцы", "knʲˈistsɨ"),
            ("турысцкі", "turˈɨskʲi"),
            ("смяешся", "sʲmʲajˈɛsʲːa"),
            ("здароўе", "zdarˈowjɛ"),
            ("гузік", "ɡˈuzʲik"),
            ("мазгі", "mazɡʲˈi"),
            ("згадаць", "zɣadˈatsʲ"),
            ("па-беларуску", "pabʲɛɫarˈusku"),
            ("хто-небудзь", "xtˈonʲɛbutsʲ"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn sentence() {
        let g = crate::G2p::new(None);
        for (t, p) in [
            ("з мамай", "z mˈamaj"),
            ("з татам", "s tˈatam"),
            ("без хлеба", "bʲas xlʲˈɛba"),
            ("не быў", "nʲa bˈɨw"),
            ("брат і сястра", "brˈat ɨ sʲastrˈa"),
        ] {
            assert_eq!(g.phonemize(t, crate::Lang::Be), p, "{t}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "нуль"), (11, "адзінаццаць"), (21, "дваццаць адзін"), (100, "сто"), (2000, "дзве тысячы"), (5000, "пяць тысяч")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}
