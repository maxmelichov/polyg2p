//! Signs between two numbers that are neither a sum nor a telephone number, written out before the numbers of a text are
//! read: mixed fractions (`3½ hours`, `2 1/2 tazas`), the halves, thirds and quarters of the languages without a reader of
//! their own for them, ranges before a noun (`2-3 Tage`), clock ranges (`9:00-17:00`), scores and ratios (`3:1`), and
//! ranges of weekdays (`Mo.-Fr.`).
//!
//! Sources of the words: English Wiktionary, translation tables of "half", "one and a half", "third", "quarter",
//! "three-quarters" and the entries साढ़े, सवा, पौने, साढे, সাড়ে, দেড়, અઢી, అర, അര, ಅರ್ಧ, முக்கால், മുക്കാൽ, ግማሽ, rưỡi, uhhafu,
//! isiqingatha, theluthi, robo, កន្លះ, ခွဲ (facts, no text copied); weekday names and their short forms: Unicode CLDR
//! (common/main, Unicode-3.0).

use crate::Lang;

/// The words of the common fractions of a language.
struct Part {
    lang: Lang,
    /// `1/2` before a noun or alone; masculine|feminine where the noun decides; empty: read elsewhere
    half: &'static str,
    /// `N½`: `{}` is the number; masculine|feminine; empty: the number, `and` and the fraction
    n_half: &'static str,
    /// `1½` where it is a word of its own, masculine|feminine
    one_half: &'static str,
    /// the word between a number and a fraction (`3¼`)
    and: &'static str,
    /// 1/3, 2/3, 1/4, 3/4; empty: read elsewhere
    parts: [&'static str; 4],
    /// the half stands after the noun: `tres horas y media`
    after: bool,
}

const NONE: [&str; 4] = ["", "", "", ""];

const fn part(lang: Lang, half: &'static str, n_half: &'static str, one_half: &'static str, and: &'static str, parts: [&'static str; 4]) -> Part {
    Part { lang, half, n_half, one_half, and, parts, after: false }
}

const fn after(p: Part) -> Part {
    Part { after: true, ..p }
}

const PARTS: &[Part] = &[
    part(Lang::En, "", "{} and a half", "", "and", ["", "", "", ""]),
    part(Lang::De, "", "{}einhalb", "eineinhalb", "und", NONE),
    after(part(Lang::Fr, "", "{} et demi|{} et demie", "", "et", NONE)),
    after(part(Lang::Es, "medio|media", "{} y medio|{} y media", "", "y", NONE)),
    after(part(Lang::It, "mezzo|mezza", "{} e mezzo", "", "e", NONE)),
    after(part(Lang::Pt, "meio|meia", "{} e meio|{} e meia", "", "e", NONE)),
    after(part(Lang::Ca, "mig|mitja", "{} i mig|{} i mitja", "", "i", ["un terç", "dos terços", "un quart", "tres quarts"])),
    after(part(Lang::Ro, "jumătate de", "{} și jumătate", "", "și", ["o treime", "două treimi", "un sfert", "trei sferturi"])),
    part(Lang::Nl, "", "{} en een half", "anderhalf", "en", NONE),
    part(Lang::Af, "'n halwe", "{} en 'n half", "", "en", ["'n derde", "twee derdes", "'n kwart", "driekwart"]),
    part(Lang::Lb, "hallef", "{} an en hallef", "", "an", NONE),
    part(Lang::Sv, "en halv", "{} och en halv", "", "och", ["en tredjedel", "två tredjedelar", "en fjärdedel", "tre fjärdedelar"]),
    part(Lang::Da, "en halv", "{} og en halv", "halvanden", "og", ["en tredjedel", "to tredjedele", "en fjerdedel", "tre fjerdedele"]),
    part(Lang::Nb, "en halv", "{} og en halv", "halvannen", "og", ["en tredjedel", "to tredjedeler", "en firedel", "tre firedeler"]),
    part(Lang::Pl, "pół", "{} i pół", "półtora|półtorej", "i", NONE),
    part(Lang::Cs, "půl", "{} a půl", "", "a", NONE),
    part(Lang::Sk, "pol", "{} a pol", "", "a", ["tretina", "dve tretiny", "štvrtina", "tri štvrtiny"]),
    part(Lang::Sl, "pol", "{} in pol", "", "in", ["tretjina", "dve tretjini", "četrtina", "tri četrtine"]),
    part(Lang::Hr, "pola", "{} i pol", "", "i", ["trećina", "dvije trećine", "četvrtina", "tri četvrtine"]),
    part(Lang::Bs, "pola", "{} i pol", "", "i", ["trećina", "dvije trećine", "četvrtina", "tri četvrtine"]),
    part(Lang::Sr, "pola", "{} i po", "", "i", ["trećina", "dve trećine", "četvrtina", "tri četvrtine"]),
    part(Lang::Bg, "половин", "{} и половина", "", "и", ["една трета", "две трети", "една четвърт", "три четвърти"]),
    part(Lang::Mk, "половина", "{} и пол", "", "и", ["една третина", "две третини", "една четвртина", "три четвртини"]),
    part(Lang::Ru, "", "{} с половиной", "полтора|полторы", "и", NONE),
    part(Lang::Uk, "пів", "{} з половиною", "півтора|півтори", "і", NONE),
    part(Lang::Be, "палова", "{} з паловай", "паўтара|паўтары", "і", ["траціна", "дзве траціны", "чвэрць", "тры чвэрці"]),
    part(Lang::Lt, "pusė", "{} su puse", "pusantro|pusantros", "ir", ["trečdalis", "du trečdaliai", "ketvirtis", "trys ketvirčiai"]),
    part(Lang::Lv, "puse", "{} ar pusi", "pusotra|pusotras", "un", ["trešdaļa", "divas trešdaļas", "ceturtdaļa", "trīs ceturtdaļas"]),
    part(Lang::Et, "pool", "{} ja pool", "poolteist", "ja", ["kolmandik", "kaks kolmandikku", "veerand", "kolm neljandikku"]),
    part(Lang::Fi, "puoli", "{} ja puoli", "puolitoista", "ja", ["kolmasosa", "kaksi kolmasosaa", "neljäsosa", "kolme neljäsosaa"]),
    part(Lang::Hu, "fél", "{} és fél", "másfél", "és", ["egyharmad", "kétharmad", "negyed", "háromnegyed"]),
    part(Lang::El, "μισό|μισή", "{} και μισό|{} και μισή", "", "και", NONE),
    part(Lang::Tr, "yarım", "{} buçuk", "", "", ["üçte bir", "üçte iki", "çeyrek", "dörtte üç"]),
    part(Lang::Az, "yarım", "{} yarım", "", "", ["üçdə bir", "üçdə iki", "dörddə bir", "dörddə üç"]),
    part(Lang::Uz, "yarim", "{} yarim", "", "", ["uchdan bir", "uchdan ikki", "chorak", "toʻrtdan uch"]),
    part(Lang::Kk, "жарты", "{} жарым", "", "", ["үштен бір", "үштен екі", "төрттен бір", "төрттен үш"]),
    part(Lang::Mn, "хагас", "{} хагас", "", "", ["гуравны нэг", "гуравны хоёр", "дөрөвний нэг", "дөрөвний гурав"]),
    part(Lang::Hy, "կես", "{} ու կես", "", "ու", ["մեկ երրորդ", "երկու երրորդ", "մեկ քառորդ", "երեք քառորդ"]),
    part(Lang::Hyw, "կէս", "{} ու կէս", "", "ու", ["մէկ երրորդ", "երկու երրորդ", "մէկ քառորդ", "երեք քառորդ"]),
    part(Lang::Ka, "ნახევარი", "{}ნახევარი", "", "და", ["მესამედი", "ორი მესამედი", "მეოთხედი", "სამი მეოთხედი"]),
    part(Lang::Sq, "gjysmë", "{} e gjysmë", "", "e", ["një e treta", "dy të tretat", "një e katërta", "tre të katërtat"]),
    part(Lang::La, "dimidium", "{} et dimidium", "", "et", NONE),
    part(Lang::Eo, "duona", "{} kaj duono", "", "kaj", ["triono", "du trionoj", "kvarono", "tri kvaronoj"]),
    part(Lang::Hi, "आधा", "साढ़े {}", "डेढ़", "", ["एक तिहाई", "दो तिहाई", "एक चौथाई", "तीन चौथाई"]),
    part(Lang::Mr, "अर्धा", "साडे{}", "दीड", "", ["एक तृतीयांश", "दोन तृतीयांश", "पाव", "पाऊण"]),
    part(Lang::Ne, "आधा", "साढे {}", "डेढ", "", ["एक तिहाई", "दुई तिहाई", "एक चौथाई", "तीन चौथाई"]),
    part(Lang::Bn, "আধা", "সাড়ে {}", "দেড়", "", ["এক তৃতীয়াংশ", "দুই তৃতীয়াংশ", "এক চতুর্থাংশ", "তিন চতুর্থাংশ"]),
    part(Lang::Pa, "ਅੱਧਾ", "ਸਾਢੇ {}", "ਡੇਢ", "", ["ਇੱਕ ਤਿਹਾਈ", "ਦੋ ਤਿਹਾਈ", "ਇੱਕ ਚੌਥਾਈ", "ਤਿੰਨ ਚੌਥਾਈ"]),
    part(Lang::Gu, "અડધો", "સાડા {}", "દોઢ", "", ["એક તૃતીયાંશ", "બે તૃતીયાંશ", "એક ચતુર્થાંશ", "ત્રણ ચતુર્થાંશ"]),
    part(Lang::Ta, "அரை", "{}ரை", "", "", ["மூன்றில் ஒன்று", "மூன்றில் இரண்டு", "கால்", "முக்கால்"]),
    part(Lang::Te, "అర", "{}న్నర", "", "", ["మూడో వంతు", "మూడింట రెండు వంతులు", "పావు", "ముప్పావు"]),
    part(Lang::Kn, "ಅರ್ಧ", "{}ೂವರೆ", "", "", ["ಮೂರನೇ ಒಂದು", "ಮೂರನೇ ಎರಡು", "ಕಾಲು", "ಮುಕ್ಕಾಲು"]),
    part(Lang::Ml, "അര", "{}ര", "", "", ["മൂന്നിലൊന്ന്", "മൂന്നിൽ രണ്ട്", "കാൽ", "മുക്കാൽ"]),
    after(part(Lang::Ar, "", "{} وَنِصْف", "", "وَ", ["ثُلُث", "ثُلُثَيْن", "رُبْع", "ثَلاثَة أَرْباع"])),
    part(Lang::Am, "ግማሽ", "{} ተኩል", "", "", NONE),
    part(Lang::Ti, "ፍርቂ", "{}ን ፈረቓን", "", "", NONE),
    part(Lang::Si, "බාගය", "{}හමාර", "", "", ["තුනෙන් එක", "තුනෙන් දෙක", "කාල", "තුන්කාල"]),
    part(Lang::Om, "walakkaa", "{} fi walakkaa", "", "fi", NONE),
    part(Lang::Rw, "igice", "{} n'igice", "", "", NONE),
    part(Lang::Sn, "hafu", "{} nehafu", "", "", NONE),
    part(Lang::Sw, "nusu", "{} na nusu", "", "na", ["theluthi moja", "theluthi mbili", "robo", "robo tatu"]),
    part(Lang::Ha, "rabi", "{} da rabi", "", "da", NONE),
    part(Lang::Zu, "uhhafu", "{} nohhafu", "", "", NONE),
    part(Lang::Xh, "isiqingatha", "{} nesiqingatha", "", "", NONE),
    part(Lang::Id, "setengah", "{} setengah", "", "", ["sepertiga", "dua pertiga", "seperempat", "tiga perempat"]),
    part(Lang::Ms, "setengah", "{} setengah", "", "", ["satu pertiga", "dua pertiga", "suku", "tiga suku"]),
    part(Lang::Tl, "kalahati", "{} at kalahati", "", "at", ["sangkatlo", "dalawang katlo", "sangkapat", "tatlong kapat"]),
    after(part(Lang::Vi, "nửa", "{} rưỡi", "", "", ["một phần ba", "hai phần ba", "một phần tư", "ba phần tư"])),
    part(Lang::Th, "ครึ่ง", "{}ครึ่ง", "", "", ["เศษหนึ่งส่วนสาม", "เศษสองส่วนสาม", "เศษหนึ่งส่วนสี่", "เศษสามส่วนสี่"]),
    part(Lang::Lo, "ເຄິ່ງ", "{} ເຄິ່ງ", "", "", NONE),
    part(Lang::Km, "កន្លះ", "{} កន្លះ", "", "", ["មួយភាគបី", "ពីរភាគបី", "មួយភាគបួន", "បីភាគបួន"]),
    part(Lang::My, "တစ်ဝက်", "{} ခွဲ", "", "", ["သုံးပုံတစ်ပုံ", "သုံးပုံနှစ်ပုံ", "လေးပုံတစ်ပုံ", "လေးပုံသုံးပုံ"]),
    part(Lang::Ko, "", "{}과 이분의 일", "", "과", NONE),
    part(Lang::Ja, "2分の1", "{}と2分の1", "", "と", ["3分の1", "3分の2", "4分の1", "4分の3"]),
    part(Lang::Zh, "二分之一", "{}又二分之一", "", "又", ["三分之一", "三分之二", "四分之一", "四分之三"]),
    part(Lang::ZhTw, "二分之一", "{}又二分之一", "", "又", ["三分之一", "三分之二", "四分之一", "四分之三"]),
    part(Lang::Yue, "二分之一", "{}又二分之一", "", "又", ["三分之一", "三分之二", "四分之一", "四分之三"]),
];

/// Nouns that stand with `demi(e)` in the feminine.
const FR_FEM: &[&str] = &[
    "heure", "année", "minute", "seconde", "journée", "semaine", "tasse", "cuillère", "cuillerée", "tonne", "page", "bouteille", "tablette", "tranche", "livre", "douzaine", "gousse", "étoile", "part",
];
/// Masculine nouns in -a.
const A_MASC: &[&str] = &["día", "dia", "mapa", "problema", "programa", "tema", "sistema", "kilograma", "quilograma", "grama", "miligrama", "planeta", "clima", "cometa", "euro"];

/// Is the noun after the number feminine, by its form?
fn feminine(lang: Lang, noun: &str) -> bool {
    let w = noun.to_lowercase();
    let one = w.strip_suffix('s').unwrap_or(&w);
    match lang {
        Lang::Es | Lang::Pt | Lang::Ca => (one.ends_with('a') || lang == Lang::Ca && w.ends_with("es")) && !A_MASC.contains(&one),
        Lang::It => (w.ends_with('a') || matches!(w.as_str(), "ore" | "tazze" | "settimane" | "pagine" | "bottiglie")) && !A_MASC.contains(&w.as_str()),
        Lang::Fr => FR_FEM.contains(&one),
        // the genitive singular after a fraction
        Lang::Pl | Lang::Ru | Lang::Be | Lang::Cs | Lang::Sk => w.ends_with(['y', 'i', 'ы', 'и', 'і']) || lang == Lang::Pl && w.ends_with("ji"),
        Lang::Uk => w.ends_with(['и', 'і']),
        Lang::Hr | Lang::Sr | Lang::Bs => w.ends_with(['e', 'е']),
        Lang::Lt => w.ends_with("os"),
        Lang::Lv => w.ends_with("as"),
        Lang::El => w.ends_with(['α', 'η']) || w.ends_with("ες"),
        _ => false,
    }
}

/// `2` before a feminine noun, where the words between them would hide the noun from the number: dwie i pół godziny.
fn two(lang: Lang) -> &'static str {
    match lang {
        Lang::Pl => "dwie",
        Lang::Ru => "две",
        Lang::Uk => "дві",
        Lang::Be => "дзве",
        Lang::Cs => "dvě",
        Lang::Sk => "dve",
        Lang::Sr => "dve",
        Lang::Hr | Lang::Bs => "dvije",
        Lang::Lt => "dvi",
        Lang::Lv => "divas",
        _ => "",
    }
}

fn pick(s: &'static str, fem: bool) -> &'static str {
    match s.split_once('|') {
        Some((m, f)) => if fem { f } else { m },
        None => s,
    }
}

/// The words between two numbers of a range before a noun, for the languages that say one (dos-tres, два-три, iki üç and
/// दो-तीन are said without one).
fn range(lang: Lang) -> &'static str {
    match lang {
        Lang::De | Lang::Lb | Lang::Nl | Lang::Da | Lang::Nb | Lang::Sv | Lang::Af | Lang::Fr | Lang::Es | Lang::It | Lang::Pt | Lang::Ca | Lang::Ro | Lang::Eo | Lang::Cs | Lang::Sk | Lang::Sl
        | Lang::Hr | Lang::Sr | Lang::Bs | Lang::Et => crate::units::lang(lang).map_or("", |u| u.range),
        _ => "",
    }
}

/// The word between the numbers of a score or a ratio (`3:1`), and whether a score is also written with a hyphen.
fn score(lang: Lang) -> (&'static str, bool) {
    match lang {
        Lang::De | Lang::Lb => ("zu", false),
        Lang::Fr => ("à", true),
        Lang::Es | Lang::It | Lang::Pt | Lang::Ca => ("a", true),
        Lang::Ro => ("la", true),
        Lang::Ja => ("対", false),
        _ => ("", false),
    }
}

/// Prepositions that follow a score, not a counted noun: `perdu 1-3 contre Lyon`.
const NOT_COUNTED: &[&str] = &["gegen", "contre", "face", "contra", "contro", "in", "im", "en", "em", "au", "à", "a", "al", "ante", "för", "mot", "mod", "tegen", "und", "et", "y", "e", "i", "și", "și", "och", "og", "proti", "oder", "ou", "o"];

struct Week {
    lang: Lang,
    /// short forms from Monday on, small letters, without the period
    short: [&'static str; 7],
    from: [&'static str; 7],
    /// the second day, where its form differs
    to: Option<[&'static str; 7]>,
    /// before the first day, between the two
    words: [&'static str; 2],
}

const fn week(lang: Lang, short: [&'static str; 7], from: [&'static str; 7], words: [&'static str; 2]) -> Week {
    Week { lang, short, from, to: None, words }
}

const WEEKS: &[Week] = &[
    week(Lang::En, ["mon", "tue|tues", "wed", "thu|thur|thurs", "fri", "sat", "sun"], ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"], ["", "to"]),
    week(Lang::De, ["mo", "di", "mi", "do", "fr", "sa", "so"], ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"], ["", "bis"]),
    week(Lang::Fr, ["lun", "mar", "mer", "jeu", "ven", "sam", "dim"], ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"], ["", "à"]),
    week(Lang::Es, ["lun", "mar", "mié|mie", "jue", "vie", "sáb|sab", "dom"], ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"], ["", "a"]),
    week(Lang::It, ["lun", "mar", "mer", "gio", "ven", "sab", "dom"], ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"], ["da", "a"]),
    week(Lang::Ro, ["lun|lu", "mar|ma", "mie|mi", "joi|jo", "vin|vi", "sâm|sâ|sb", "dum|du"], ["luni", "marți", "miercuri", "joi", "vineri", "sâmbătă", "duminică"], ["de", "până"]),
    week(Lang::Pt, ["seg", "ter", "qua", "qui", "sex", "sáb|sab", "dom"], ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"], ["", "a"]),
    week(Lang::Ca, ["dl", "dt", "dc", "dj", "dv", "ds", "dg"], ["dilluns", "dimarts", "dimecres", "dijous", "divendres", "dissabte", "diumenge"], ["", "a"]),
    week(Lang::Nl, ["ma", "di", "wo", "do", "vr", "za", "zo"], ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"], ["", "tot"]),
    week(Lang::Da, ["man", "tirs|tir", "ons", "tors|tor", "fre", "lør", "søn"], ["mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag"], ["", "til"]),
    week(Lang::Nb, ["man", "tir|tirs", "ons", "tor|tors", "fre", "lør", "søn"], ["mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag"], ["", "til"]),
    week(Lang::Sv, ["mån", "tis", "ons", "tors|tor", "fre", "lör", "sön"], ["måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag", "söndag"], ["", "till"]),
    week(Lang::Cs, ["po", "út", "st", "čt", "pá", "so", "ne"], ["pondělí", "úterý", "středa", "čtvrtek", "pátek", "sobota", "neděle"], ["", "až"]),
    week(Lang::Sk, ["po", "ut", "st", "št", "pi", "so", "ne"], ["pondelok", "utorok", "streda", "štvrtok", "piatok", "sobota", "nedeľa"], ["", "až"]),
    Week {
        lang: Lang::Pl,
        short: ["pon|pn", "wt", "śr", "czw|cz", "pt", "sob|sb", "niedz|nd"],
        from: ["poniedziałku", "wtorku", "środy", "czwartku", "piątku", "soboty", "niedzieli"],
        to: None,
        words: ["od", "do"],
    },
    Week {
        lang: Lang::Ru,
        short: ["пн", "вт", "ср", "чт", "пт", "сб", "вс"],
        from: ["понедельника", "вторника", "среды", "четверга", "пятницы", "субботы", "воскресенья"],
        to: Some(["понедельник", "вторник", "среду", "четверг", "пятницу", "субботу", "воскресенье"]),
        words: ["с", "по"],
    },
    Week {
        lang: Lang::Uk,
        short: ["пн", "вт", "ср", "чт", "пт", "сб", "нд"],
        from: ["понеділка", "вівторка", "середи", "четверга", "п'ятниці", "суботи", "неділі"],
        to: Some(["понеділок", "вівторок", "середу", "четвер", "п'ятницю", "суботу", "неділю"]),
        words: ["з", "по"],
    },
    week(Lang::El, ["δευ", "τρί|τρι", "τετ", "πέμ|πεμ", "παρ", "σάβ|σαβ", "κυρ"], ["Δευτέρα", "Τρίτη", "Τετάρτη", "Πέμπτη", "Παρασκευή", "Σάββατο", "Κυριακή"], ["", "έως"]),
    week(Lang::Tr, ["pzt|pts", "sal", "çar|çrş", "per|prş", "cum", "cmt|cts", "paz"], ["pazartesi", "salı", "çarşamba", "perşembe", "cuma", "cumartesi", "pazar"], ["", "ile"]),
    week(Lang::Id, ["sen", "sel", "rab", "kam", "jum", "sab", "min"], ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"], ["", "sampai"]),
    week(Lang::Vi, ["t2", "t3", "t4", "t5", "t6", "t7", "cn"], ["thứ hai", "thứ ba", "thứ tư", "thứ năm", "thứ sáu", "thứ bảy", "chủ nhật"], ["", "đến"]),
    week(Lang::Hi, ["सोम", "मंगल", "बुध", "गुरु", "शुक्र", "शनि", "रवि"], ["सोमवार", "मंगलवार", "बुधवार", "गुरुवार", "शुक्रवार", "शनिवार", "रविवार"], ["", "से"]),
    week(Lang::Mr, ["सोम", "मंगळ", "बुध", "गुरु", "शुक्र", "शनि", "रवि"], ["सोमवार", "मंगळवार", "बुधवार", "गुरुवार", "शुक्रवार", "शनिवार", "रविवार"], ["", "ते"]),
    week(Lang::Bn, ["সোম", "মঙ্গল", "বুধ", "বৃহস্পতি", "শুক্র", "শনি", "রবি"], ["সোমবার", "মঙ্গলবার", "বুধবার", "বৃহস্পতিবার", "শুক্রবার", "শনিবার", "রবিবার"], ["", "থেকে"]),
    week(Lang::Ko, ["월", "화", "수", "목", "금", "토", "일"], ["월요일", "화요일", "수요일", "목요일", "금요일", "토요일", "일요일"], ["", "에서"]),
    week(Lang::Ja, ["月", "火", "水", "木", "金", "土", "日"], ["月曜", "火曜", "水曜", "木曜", "金曜", "土曜", "日曜"], ["", "から"]),
];

const VULGAR: &[(char, usize)] = &[('½', 0), ('⅓', 1), ('⅔', 2), ('¼', 3), ('¾', 4)];
const SLASHED: [&str; 5] = ["1/2", "1/3", "2/3", "1/4", "3/4"];

/// Are ranges of weekdays (`Mo.-Fr.`) read here?
pub(crate) fn reads_week(lang: Lang) -> bool {
    WEEKS.iter().any(|w| w.lang == lang.base())
}

struct Pass<'a> {
    c: &'a [char],
    lang: Lang,
}

impl Pass<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn back(&self, i: usize) -> char {
        i.checked_sub(1).map_or('\n', |k| self.c[k])
    }
    fn dig(&self, i: usize) -> bool {
        self.at(i).is_ascii_digit()
    }
    fn run(&self, i: usize) -> usize {
        i + self.c.get(i..).map_or(0, |r| r.iter().take_while(|c| c.is_ascii_digit()).count())
    }
    fn sp(&self, i: usize) -> bool {
        matches!(self.at(i), ' ' | '\u{a0}' | '\u{202f}')
    }
    fn text(&self, a: usize, b: usize) -> String {
        self.c[a..b].iter().collect()
    }
    /// Four digits that are a year.
    fn year(&self, a: usize, b: usize) -> bool {
        b == a + 4 && matches!(self.at(a), '1' | '2')
    }
    fn word_end(&self, i: usize) -> usize {
        i + self.c.get(i..).map_or(0, |r| r.iter().take_while(|&&c| c.is_alphabetic() || crate::text::is_script_mark(c)).count())
    }

    /// Is `w` a measure: a word of the unit table, or one of kitchen and clock?
    fn measure(&self, w: &str) -> bool {
        !w.is_empty()
            && (crate::units::lang(self.lang).is_some_and(|u| u.units.iter().any(|r| r.split(['=', '|', ',']).skip(1).any(|f| f.trim_start_matches('*') == w)))
                || matches!(self.lang, Lang::Sv | Lang::Da | Lang::Nb) && matches!(w, "kopp" | "kopper" | "kop" | "glas" | "glass" | "tesked" | "matsked" | "teskefuld" | "spiseskefuld" | "teskje" | "spiseskje" | "burk" | "paket" | "påse" | "tablett" | "tablet" | "timme" | "time" | "timer" | "år" | "varv" | "sida" | "mil"))
    }

    /// A common fraction at `i`: which one and where it ends.
    fn fraction(&self, i: usize) -> Option<(usize, usize)> {
        if let Some((_, k)) = VULGAR.iter().find(|(c, _)| *c == self.at(i)) {
            return Some((*k, i + 1));
        }
        if !self.dig(i) || self.dig(i + 1) || !matches!(self.at(i + 1), '/' | '⁄') || !self.dig(i + 2) || self.dig(i + 3) || matches!(self.at(i + 3), '/' | '⁄') {
            return None;
        }
        let t: String = [self.at(i), '/', self.at(i + 2)].iter().collect();
        // 1/2-3: something else
        if matches!(self.at(i + 3), '-' | '–') && self.dig(i + 4) || matches!(self.at(i + 3), '.' | ',') && self.dig(i + 4) {
            return None;
        }
        SLASHED.iter().position(|s| *s == t).map(|k| (k, i + 3))
    }

    /// `3½`, `3 1/2`, `1/2` and the word or the unit after it.
    fn mixed(&self, i: usize) -> Option<(String, usize)> {
        let p = PARTS.iter().find(|p| p.lang == self.lang || p.lang == Lang::Ar && self.lang.ar_dialect().is_some())?;
        let (whole, at) = match self.fraction(i) {
            Some(_) => (None, i),
            None => {
                let e = self.run(i);
                // (In 2019 1/3 of the people: a year is no whole part)
                if e == i || e - i > 4 || self.year(i, e) {
                    return None;
                }
                let k = e + usize::from(self.sp(e));
                // (`3 1/2`: a whole number and a fraction; `31/2` is not)
                if k == e && self.dig(k) {
                    return None;
                }
                (Some((i, e)), k)
            }
        };
        let (which, end) = self.fraction(at)?;
        // English, German, ... read a fraction that stands alone themselves
        let next = end + usize::from(self.sp(end));
        let word = self.text(next, self.word_end(next));
        if end < self.c.len() && self.at(end).is_alphanumeric() && !crate::text::unspaced(self.at(end)) && VULGAR.iter().all(|(c, _)| *c != self.at(at)) {
            return None;
        }
        // den 3/4 2025: a date
        if whole.is_none() && matches!(self.lang, Lang::Sv | Lang::Da | Lang::Nb) && self.run(next) == next + 4 && self.dig(next) {
            return None;
        }
        // a day of the month: ngày 1/2, tanggal 1/2, día 1/2
        if whole.is_none() && matches!(self.before(i).as_str(), "ngày" | "tanggal" | "tarikh" | "día" | "dia" | "el" | "am" | "le" | "dne" | "dnia" | "tarihi" | "दिनांक" | "তারিখ") {
            return None;
        }
        let num = match whole {
            Some(_) if matches!(self.lang, Lang::De | Lang::Fr | Lang::Es | Lang::It | Lang::Pt | Lang::Ca | Lang::Ro | Lang::En | Lang::Nl | Lang::Sv | Lang::Da | Lang::Nb | Lang::Af | Lang::Lb) => "2",
            Some(_) => "2.5",
            None if matches!(self.lang, Lang::De | Lang::Fr | Lang::Es | Lang::It | Lang::Pt | Lang::Ca | Lang::Ro | Lang::En | Lang::Nl | Lang::Sv | Lang::Da | Lang::Nb | Lang::Af | Lang::Lb) => "1",
            None => "0.5",
        };
        let unit = crate::norm::unit_after(self.c, end, self.lang, num, i).map(|(w, e)| (w.strip_prefix('*').map_or(w.clone(), |p| p.split_once([' ', '\'']).map_or(p, |x| x.1).to_string()), e));
        // den 3/4, d. 3/4, lördag 3/4, 1/2 kl 10: a day and a month; den 1/2 liter is a half
        if whole.is_none() && matches!(self.lang, Lang::Sv | Lang::Da | Lang::Nb) {
            let b = self.before(i);
            // the unit in words: den 1/2 liter; den 1/4 som återstår
            let measure = self.measure(&word) || matches!(word.as_str(), "som" | "av" | "af");
            let weekday = || WEEKS.iter().find(|x| x.lang == self.lang).is_some_and(|x| x.from.iter().any(|d| b.starts_with(d)));
            let d = || self.sp(i.max(1) - 1) && self.back(i - 1) == '.' && matches!(self.back(i.max(2) - 2), 'd' | 'D') && !self.back(i.max(3) - 3).is_alphanumeric();
            if matches!(word.as_str(), "kl" | "klokken" | "klokka" | "klockan") || unit.is_none() && !measure && (b == "den" || d() || weekday()) {
                return None;
            }
        }
        let noun = unit.as_ref().map_or(word.clone(), |u| u.0.split(' ').next().unwrap_or("").to_string());
        let fem = feminine(self.lang, &noun);
        // what follows, with the unit in words, since its reader looks for a digit before it
        let tail = |t: String| -> (String, usize) {
            match &unit {
                Some((w, e)) => (format!("{t} {w}"), *e),
                None => (t, end),
            }
        };
        let Some((a, b)) = whole else {
            let w = if which == 0 { pick(p.half, fem) } else { p.parts[which - 1] };
            // before what it measures: trekvart liter, tre fjärdedels kopp; tre fjerdedele af byen
            let measured = unit.is_some() || self.measure(&word);
            let w = match (self.lang, which) {
                (Lang::Da, 3) if measured => "en kvart",
                (Lang::Da | Lang::Nb, 4) if measured => "trekvart",
                (Lang::Sv, 3) if measured => "en fjärdedels",
                (Lang::Sv, 4) if measured => "tre fjärdedels",
                _ => w,
            };
            if self.lang == Lang::De && which == 0 {
                let w = german_half(&noun)?;
                return Some(tail(w.to_string()));
            }
            // alone, the languages with a reader of fractions keep it: un medio, um meio
            if w.is_empty() || which == 0 && noun.is_empty() && matches!(self.lang, Lang::Es | Lang::It | Lang::Pt | Lang::Pl | Lang::Cs | Lang::Uk | Lang::El) {
                return VULGAR.iter().any(|(c, _)| *c == self.at(at)).then(|| (SLASHED[which].to_string(), end));
            }
            let w = if which == 0 && noun.is_empty() { w.strip_suffix(" de").unwrap_or(w) } else { w };
            return Some(tail(w.to_string()));
        };
        let d = self.text(a, b);
        let n: u32 = d.parse().ok()?;
        if which != 0 {
            let q = |s: &str, n: u32| Some(format!("{s} {n}"));
            let de = |s: &str| Some(format!("{}{s}", self.word(n).replace('+', "").replace("eins", "ein")));
            let quarter = match (self.lang, which) {
                (Lang::De, 1) => de("eindrittel"),
                (Lang::De, 2) => de("zweidrittel"),
                (Lang::De, 3) => de("einviertel"),
                (Lang::De, 4) => de("dreiviertel"),
                // सवा तीन, पौने चार
                (Lang::Hi, 3) if n > 1 => q("सवा", n),
                (Lang::Hi, 4) => q("पौने", n + 1),
                (Lang::Bn, 3) if n > 1 => q("সোয়া", n),
                (Lang::Bn, 4) => q("পৌনে", n + 1),
                _ => None,
            };
            if let Some(w) = quarter {
                return Some(tail(w));
            }
            let f = Some(p.parts[which - 1]).filter(|f| !f.is_empty()).unwrap_or(SLASHED[which]);
            let and = match self.lang {
                Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy | Lang::Ja => p.and.to_string(),
                Lang::Ko => "과 ".to_string(),
                Lang::Ar => " وَ".to_string(),
                l if l.ar_dialect().is_some() => " و".to_string(),
                _ if p.and.is_empty() => " ".to_string(),
                _ => format!(" {} ", p.and),
            };
            let f = match (self.lang, which) {
                (Lang::En, 1) => "a third",
                (Lang::En, 3) => "a quarter",
                _ => f,
            };
            return Some(tail(format!("{}{and}{f}", if self.lang == Lang::Ko { self.word(n) } else { d })));
        }
        if n == 1 && !p.one_half.is_empty() {
            return Some(tail(pick(p.one_half, fem).to_string()));
        }
        let ways = pick(p.n_half, fem);
        // two and a half: डेढ़ and ढाई are words of their own
        let own = match (self.lang, n) {
            (Lang::Hi, 2) => "ढाई",
            (Lang::Mr, 2) => "अडीच",
            (Lang::Ne, 2) => "अढाई",
            (Lang::Bn, 2) => "আড়াই",
            (Lang::Pa, 2) => "ਢਾਈ",
            (Lang::Gu, 2) => "અઢી",
            _ => "",
        };
        if !own.is_empty() {
            return Some(tail(own.to_string()));
        }
        // the number as a word where the half is joined to it
        let joined = |cut: &[char]| {
            let w = self.word(n);
            w.trim_end_matches(cut).to_string()
        };
        let w = match self.lang {
            Lang::De => joined(&[]).replace('+', ""),
            Lang::Ka => joined(&['ი']),
            Lang::Ta => joined(&['ு']),
            Lang::Kn => joined(&['ು']),
            Lang::Ml => joined(&['്']),
            Lang::Te | Lang::Mr | Lang::Ko | Lang::Th | Lang::Ti | Lang::Si => joined(&[]),
            l if n == 2 && fem && !two(l).is_empty() => two(l).to_string(),
            _ => d,
        };
        if p.after && !noun.is_empty() && (unit.is_some() || word.chars().next().is_some_and(|c| !c.is_uppercase())) {
            // tres horas y media: the unit is left for its own reader
            let half = &ways[2..];
            if p.lang == Lang::Ar {
                // ساعة ونصف; the dialects have their own word
                let half = if self.lang == Lang::Ar { half.to_string() } else { format!(" و{}", crate::text::fraction_words(self.lang, 1, 2).unwrap_or("نِصْف")) };
                let e = unit.as_ref().map_or(self.word_end(next), |u| u.1);
                return Some((if n == 1 { format!("{}{half}", self.text(next, e)) } else { format!("{w}{}{half}", self.text(end, e)) }, e));
            }
            let e = unit.as_ref().map_or(self.word_end(next), |u| u.1);
            return Some((format!("{w}{}{half}", self.text(end, e)), e));
        }
        Some(tail(ways.replace("{}", &w)))
    }

    fn word(&self, n: u32) -> String {
        crate::num::cardinal(n as u128, self.lang).join(" ")
    }

    /// The word before `i`, small letters.
    fn before(&self, i: usize) -> String {
        let mut e = i;
        while e > 0 && self.sp(e - 1) {
            e -= 1;
        }
        let mut a = e;
        while a > 0 && self.c[a - 1].is_alphabetic() {
            a -= 1;
        }
        self.text(a, e).to_lowercase()
    }

    /// The end of a clock time at `i`: `9:00`, `9h`, `9h30`, `9.00`.
    fn clock(&self, i: usize) -> Option<(usize, char)> {
        let e = self.run(i);
        let sep = self.at(e);
        if e == i || e - i > 2 || self.text(i, e).parse::<u32>().ok()? > 24 || !matches!(sep, ':' | '.' | 'h') {
            return None;
        }
        let f = self.run(e + 1);
        let ok = f == e + 3 && self.at(e + 1) < '6' || f == e + 1 && sep == 'h';
        (ok && !self.at(f).is_alphanumeric() && !(matches!(self.at(f), ':' | '.' | ',') && self.dig(f + 1))).then_some((f, sep))
    }

    fn dash(&self, i: usize) -> Option<usize> {
        let sp = self.sp(i);
        let k = i + usize::from(sp);
        (matches!(self.at(k), '-' | '–' | '—') && sp == self.sp(k + 1)).then_some(k + 1 + usize::from(sp))
    }

    /// `2-3 Tage`, `9:00-17:00`, `3:1`, `3-1`.
    fn between(&self, i: usize) -> Option<(String, usize)> {
        if let Some((e, sep)) = self.clock(i) {
            if let Some(s2) = self.dash(e) {
                if let Some((e2, sep2)) = self.clock(s2) {
                    let r = crate::units::lang(self.lang).map_or("", |u| u.range);
                    if sep == sep2 && !r.is_empty() && !r.starts_with('-') && self.lang != Lang::En && !(sep == '.' && self.text(i, e).len() < 4 && self.before(i).is_empty()) {
                        let od = if self.lang == Lang::Pl && self.before(i) != "od" { "od " } else { "" };
                        return Some((format!("{od}{} {r} {}", self.text(i, e), self.text(s2, e2)), e2));
                    }
                }
            }
        }
        let e = self.run(i);
        if e - i > 3 || e - i > 1 && self.at(i) == '0' {
            return None;
        }
        let a: u32 = self.text(i, e).parse().ok()?;
        let (w, hyphen) = score(self.lang);
        if self.at(e) == ':' && self.dig(e + 1) && !w.is_empty() {
            let e2 = self.run(e + 1);
            let free = !(self.at(e2).is_alphanumeric() && !crate::text::unspaced(self.at(e2))) && !(matches!(self.at(e2), ':' | '.' | ',' | '/') && self.dig(e2 + 1));
            // `3:15` is a time
            if e2 == e + 2 && free {
                let sp = if self.lang == Lang::Ja { "" } else { " " };
                return Some((format!("{a}{sp}{w}{sp}{}", self.text(e + 1, e2)), e2));
            }
            return None;
        }
        let s2 = self.dash(e)?;
        let e2 = self.run(s2);
        if e2 == s2 || e2 - s2 > 3 || e2 - s2 > 1 && self.at(s2) == '0' || self.at(e2).is_alphanumeric() || matches!(self.at(e2), '-' | '–' | '/' | ':' | '°' | '€' | '$') || matches!(self.at(e2), '.' | ',') && self.dig(e2 + 1) {
            return None;
        }
        // 50–60 % (elsewhere read with its sign in num.rs)
        let percent = self.at(e2 + usize::from(self.sp(e2))) == '%';
        if percent && !matches!(self.lang, Lang::De | Lang::Sv | Lang::Da | Lang::Nb) {
            return None;
        }
        let b: u32 = self.text(s2, e2).parse().ok()?;
        let n = e2 + usize::from(self.sp(e2));
        let noun = self.text(n, self.word_end(n)).to_lowercase();
        let counted = percent || n > e2 && !noun.is_empty() && !NOT_COUNTED.contains(&noun.as_str());
        let r = range(self.lang);
        if a < b && counted && !r.is_empty() && !(self.lang == Lang::It && b == a + 1) {
            // första till femte maj
            if self.lang == Lang::Sv && b <= 31 && crate::days::any_month(Lang::Sv, &noun) {
                return Some((format!("{} {r} {}", crate::days::swedish(a)?, crate::days::swedish(b)?), e2));
            }
            return Some((format!("{a} {r} {b}"), e2));
        }
        if hyphen && !counted && !self.sp(e) && a < 100 && b < 100 && (noun.is_empty() || !w.is_empty()) {
            return Some((format!("{a} {w} {b}"), e2));
        }
        None
    }

    /// `Mo.-Fr.`, `lun-ven`.
    fn weekdays(&self, i: usize) -> Option<(String, usize)> {
        let w = WEEKS.iter().find(|w| w.lang == self.lang)?;
        let day = |i: usize| -> Option<(usize, usize)> {
            // (no name in the table is longer; a line of a script without spaces is one word)
            let mut e = i + self.c.get(i..).map_or(0, |r| r.iter().take(16).take_while(|&&c| c.is_alphabetic() || crate::text::is_script_mark(c)).count());
            if self.lang == Lang::Vi && self.dig(e) {
                e += 1;
            }
            let t = self.text(i, e).to_lowercase();
            // (German Mo, never the word so or do)
            if t.is_empty() || matches!(self.lang, Lang::De | Lang::Nl | Lang::En | Lang::Id | Lang::Vi) && t.chars().count() <= 3 && self.lang != Lang::Nl && !self.at(i).is_uppercase() {
                return None;
            }
            w.short.iter().position(|s| s.split('|').any(|x| x == t)).map(|k| (k, e))
        };
        let (a, e) = day(i)?;
        let dot = self.at(e) == '.';
        let k = e + usize::from(dot);
        let s2 = if matches!(self.lang, Lang::Ko | Lang::Ja) {
            matches!(self.at(k), '-' | '–' | '~' | '～' | '〜').then_some(k + 1)?
        } else {
            self.dash(k)?
        };
        let (b, e2) = day(s2)?;
        if a == b || self.at(e2).is_alphanumeric() && !matches!(self.lang, Lang::Ja | Lang::Ko) {
            return None;
        }
        // the period of the abbreviation, unless it also ends the sentence
        let end = e2 + usize::from(dot && self.at(e2) == '.' && !(e2 + 1 >= self.c.len() || self.at(e2 + 1) == '\n' || self.sp(e2 + 1) && self.at(e2 + 2).is_uppercase()));
        let to = w.to.as_ref().unwrap_or(&w.from)[b];
        let from = w.from[a];
        let [pre, mid] = w.words;
        let text = match self.lang {
            Lang::Ja | Lang::Ko => format!("{from}{mid}{}{to}", if self.lang == Lang::Ko { " " } else { "" }),
            _ if pre.is_empty() || self.before(i) == pre => format!("{from} {mid} {to}"),
            _ => format!("{pre} {from} {mid} {to}"),
        };
        Some((text, end))
    }
}

/// `1/2` before a German noun of a recipe or a timetable: ein halber Liter, eine halbe Stunde, ein halbes Kilo.
fn german_half(noun: &str) -> Option<&'static str> {
    Some(match noun {
        "Liter" | "Tag" | "Monat" | "Meter" | "Kilometer" | "Zentimeter" | "Milliliter" | "Teelöffel" | "Esslöffel" | "Becher" | "Apfel" | "Teil" | "Euro" | "Würfel" | "Bund" => "ein halber",
        "Stunde" | "Minute" | "Tasse" | "Zwiebel" | "Packung" | "Flasche" | "Portion" | "Seite" | "Zitrone" | "Million" | "Tonne" | "Dose" | "Scheibe" | "Tablette" | "Woche" => "eine halbe",
        "Jahr" | "Kilo" | "Kilogramm" | "Gramm" | "Pfund" | "Glas" | "Dutzend" | "Päckchen" | "Prozent" => "ein halbes",
        _ => return None,
    })
}

/// The text with these in words; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let b = text.as_bytes();
    let vulgar = b.windows(2).any(|w| w[0] == 0xC2 && (0xBC..=0xBE).contains(&w[1])) || text.contains(['⅓', '⅔']);
    let signs = b.windows(2).any(|w| w[0].is_ascii_digit() && matches!(w[1], b'/' | b':' | b'-' | b' ' | 0xE2 | b'h') || w[1].is_ascii_digit() && matches!(w[0], b'/' | b':'));
    // a hyphen or a tilde that may join two weekdays
    let days = b.iter().any(|x| matches!(x, b'-' | b'~')) || !text.is_ascii() && text.contains(['–', '～', '〜']);
    if !vulgar && !signs && !days {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let p = Pass { c: &c, lang: if lang == Lang::ZhTw { lang } else { lang.base() } };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let x = c[i];
        let prev = p.back(i);
        let free = !(prev.is_alphanumeric() && !(crate::text::unspaced(prev) || ('가'..='힣').contains(&prev)))
            && !(matches!(prev, '.' | ',' | '/' | ':' | '-' | '–' | '_' | '#' | '@' | '€' | '$' | '£' | '+') && i > 1 && (c[i - 2].is_alphanumeric() || matches!(prev, '€' | '$' | '£')));
        let found = if x.is_ascii_digit() || VULGAR.iter().any(|(v, _)| *v == x) {
            // (the tail of a number written with spaces)
            let tail = i > 1 && p.sp(i - 1) && c[i - 2].is_ascii_digit() && !(i > 4 && p.year(i - 5, i - 1) && c[i - 5..i - 1].iter().all(char::is_ascii_digit) && !p.back(i - 5).is_alphanumeric() && p.fraction(i).is_some());
            if free && !tail { p.mixed(i).or_else(|| x.is_ascii_digit().then(|| p.between(i)).flatten()) } else { None }
        } else if days && free && x.is_alphabetic() {
            p.weekdays(i)
        } else {
            None
        };
        if let Some((w, e)) = found {
            // -7½ Grad: the number is a word now, so the sign before it has to be one too
            if matches!(prev, '-' | '\u{2212}') && !x.is_alphabetic() && !w.starts_with(|c: char| c.is_ascii_digit()) {
                // (the word before is enough)
                let signed = format!("{}0", c[i.saturating_sub(24)..i].iter().collect::<String>());
                if let Some(minus) = crate::text::minus_word(lang).filter(|_| crate::text::spell_minus(&signed, lang) != signed) {
                    out.pop();
                    out.push_str(minus);
                    out.push(' ');
                }
            }
            out.push_str(&w);
            if p.at(e).is_alphanumeric() && !crate::text::unspaced(p.at(e)) {
                out.push(' ');
            }
            (i, changed) = (e, true);
            continue;
        }
        // whole numbers and words, so that nothing starts inside them
        let e = if x.is_ascii_digit() { p.run(i) } else if x.is_alphabetic() && !crate::text::unspaced(x) { p.word_end(i) } else { i + 1 };
        out.extend(&c[i..e.max(i + 1)]);
        i = e.max(i + 1);
    }
    changed.then_some(out)
}
