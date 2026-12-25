//! Short forms next to a number, written out before anything else is read: `S. 45` (Seite), `p. 45` (página), `№ 5`,
//! `50 %` in the languages that say the percent word first (asilimia hamsini), the currency signs of one country (₴ ₺ ৳),
//! endings joined to digits in the languages of India (`22वीं`, `27টি`, `1990களில்`), years said in hundreds (उन्नीस सौ
//! अट्ठानवे), and the unit symbols and clock times of Japanese.
//!
//! Sources: currency names, percent patterns, ordinals of Hindi, Marathi, Nepali, Bengali, Punjabi, Gujarati and Telugu and the
//! unit names of Japanese and Arabic: Unicode CLDR (common/main, common/rbnf; Unicode-3.0). Years in hundreds: the Hindi
//! grammar of NeMo-text-processing (Apache-2.0). The written abbreviations are those of the school grammars and the
//! orthographic dictionaries of each language (facts).

use crate::cursor::{digit, value, Cursor};
use crate::Lang;

/// An abbreviation before a number: (language, as written, the word).
const BEFORE: &[(&str, &[(&str, &str)])] = &[
    ("en", &[("№", "number"), ("Nº", "number"), ("nº", "number")]),
    ("de", &[("S.", "Seite"), ("Art.", "Artikel"), ("Kap.", "Kapitel"), ("Rn.", "Randnummer"), ("№", "Nummer")]),
    ("fr", &[("p.", "page"), ("№", "numéro"), ("art.", "article")]),
    ("es", &[("n.º", "número"), ("n.°", "número"), ("N.º", "número"), ("nº", "número"), ("Nº", "número"), ("n°", "número"), ("N°", "número"), ("№", "número"), ("p.", "página")]),
    ("pt", &[("n.º", "número"), ("n.°", "número"), ("N.º", "número"), ("nº", "número"), ("Nº", "número"), ("n°", "número"), ("№", "número"), ("p.", "página"), ("art.", "artigo"), ("Art.", "artigo")]),
    ("it", &[("n°", "numero"), ("N°", "numero"), ("nº", "numero"), ("№", "numero"), ("N.", "numero")]),
    ("ca", &[("núm.", "número"), ("nº", "número"), ("n.º", "número"), ("№", "número"), ("pàg.", "pàgina"), ("p.", "pàgina")]),
    ("ro", &[("pag.", "pagina"), ("p.", "pagina"), ("№", "numărul")]),
    ("nl", &[("p.", "pagina"), ("art.", "artikel"), ("№", "nummer")]),
    ("sv", &[("kl", "klockan"), ("Kl", "Klockan"), ("s.", "sida"), ("sid.", "sida"), ("kap.", "kapitel"), ("№", "nummer")]),
    ("da", &[("kl", "klokken"), ("Kl", "Klokken"), ("s.", "side"), ("kap.", "kapitel"), ("№", "nummer")]),
    ("nb", &[("kl", "klokka"), ("Kl", "Klokka"), ("s.", "side"), ("kap.", "kapittel"), ("№", "nummer")]),
    ("fi", &[("s.", "sivu"), ("n:o", "numero"), ("nro", "numero")]),
    ("pl", &[("s.", "strona"), ("Nr", "numer"), ("nr", "numer"), ("art.", "artykuł"), ("Art.", "artykuł"), ("rozdz.", "rozdział"), ("tab.", "tabela"), ("rys.", "rysunek"), ("№", "numer")]),
    ("cs", &[("č.", "číslo"), ("s.", "strana"), ("str.", "strana"), ("čl.", "článek"), ("kap.", "kapitola"), ("№", "číslo")]),
    ("sk", &[("č.", "číslo"), ("s.", "strana"), ("str.", "strana"), ("čl.", "článok"), ("№", "číslo")]),
    ("ru", &[("с.", "страница"), ("д.", "дом"), ("кв.", "квартира"), ("ок.", "около"), ("Ок.", "около"), ("гл.", "глава"), ("ст.", "статья"), ("п.", "пункт")]),
    ("uk", &[("с.", "сторінка"), ("бл.", "близько"), ("Бл.", "близько"), ("кв.", "квартира"), ("гл.", "глава"), ("ст.", "стаття"), ("п.", "пункт")]),
    ("bg", &[("№", "номер"), ("с.", "страница")]),
    ("mk", &[("№", "број")]),
    ("mn", &[("№", "дугаар")]),
    ("el", &[("σελ.", "σελίδα"), ("αρ.", "αριθμός"), ("αριθ.", "αριθμός"), ("κεφ.", "κεφάλαιο"), ("№", "αριθμός")]),
    ("tr", &[("No:", "numara"), ("no:", "numara"), ("№", "numara")]),
    ("vi", &[("tr.", "trang"), ("Tr.", "trang"), ("Q.", "quận"), ("P.", "phường"), ("№", "số")]),
    ("sw", &[("Na.", "namba"), ("na.", "namba"), ("Sh.", "shilingi"), ("Sh", "shilingi"), ("TSh", "shilingi"), ("KSh", "shilingi"), ("Tsh", "shilingi"), ("Ksh", "shilingi")]),
    ("hi", &[("पृ.", "पृष्ठ"), ("नं.", "नंबर"), ("क्र.", "क्रमांक")]),
    ("mr", &[("पृ.", "पृष्ठ"), ("नं.", "नंबर"), ("क्र.", "क्रमांक")]),
    ("ne", &[("पृ.", "पृष्ठ"), ("नं.", "नम्बर")]),
    ("bn", &[("পৃ.", "পৃষ্ঠা"), ("নং", "নম্বর")]),
    ("pa", &[("ਪੰ.", "ਪੰਨਾ"), ("ਨੰ.", "ਨੰਬਰ")]),
    ("gu", &[("પૃ.", "પૃષ્ઠ"), ("નં.", "નંબર")]),
    ("ta", &[("பக்.", "பக்கம்"), ("எண்.", "எண்")]),
    ("te", &[("పే.", "పేజీ"), ("నం.", "నంబర్")]),
    ("kn", &[("ಪು.", "ಪುಟ"), ("ನಂ.", "ನಂಬರ್")]),
    ("ml", &[("പേ.", "പേജ്"), ("നം.", "നമ്പർ")]),
    ("ar", &[("ص.", "صَفْحَة"), ("ص", "صَفْحَة"), ("№", "رَقَم")]),
    ("fa", &[("ص.", "صفحهٔ"), ("ص", "صفحهٔ")]),
    ("ur", &[("ص", "صفحہ"), ("ص.", "صفحہ"), ("نمبر.", "نمبر")]),
];

/// Abbreviations read in full wherever they stand: (language, as written, the words).
const ANY: &[(&str, &[(&str, &str)])] = &[
    ("de", &[("Z. B.", "Zum Beispiel"), ("Z.B.", "Zum Beispiel")]),
    ("fr", &[("bd ", "boulevard ")]),
    ("ru", &[("см.", "смотри"), ("См.", "смотри")]),
    ("kk", &[("шаршы км", "шаршы километр"), ("шаршы м", "шаршы метр"), ("текше м", "текше метр")]),
    ("vi", &[("VD:", "ví dụ"), ("vd:", "ví dụ"), ("VD.", "ví dụ"), ("TP.HCM", "thành phố Hồ Chí Minh"), ("TP. HCM", "thành phố Hồ Chí Minh")]),
    ("sw", &[("K.m.", "kwa mfano"), ("k.m.", "kwa mfano")]),
    // CLDR, the short and the long names of the units (कि॰मी॰: किलोमीटर); कि.मी. is in data/signs
    ("hi", &[("कि॰मी॰", "किलोमीटर"), ("कि.ग्रा.", "किलोग्राम"), ("कि॰ग्रा॰", "किलोग्राम")]),
    ("mr", &[("कि.ग्रॅ.", "किलोग्रॅम")]),
    ("te", &[("కి.గ్రా.", "కిలోగ్రాములు")]),
    ("ne", &[("कि.मि.", "किलोमिटर"), ("कि.मी.", "किलोमिटर")]),
];

/// Words after which см. is a measure.
const MANY_CM: &[&str] = &["несколько", "пару", "сколько", "столько", "десяток", "пять", "шесть", "семь", "восемь", "девять", "десять", "двадцать", "тридцать", "сорок", "пятьдесят", "сто"];

/// Abbreviations after a number (a year, an amount, an hour), with or without the space: (language, as written, the word).
/// CLDR writes the year `y թ.` in Armenian, `y ж.` in Kazakh, `y წ.` in Georgian.
const AFTER: &[(&str, &[(&str, &str)])] = &[
    ("hy", &[("թթ.", "թվականներ"), ("թ.", "թվական"), ("թթ", "թվականներ"), ("թ", "թվական")]),
    ("hyw", &[("թ.", "թուական"), ("թ", "թուական")]),
    ("kk", &[("ж.", "жыл"), ("тг", "теңге"), ("тг.", "теңге")]),
    ("ka", &[("წ.", "წელი")]),
    ("mk", &[("ч.", "часот"), ("год.", "година")]),
];

/// Signs of one country's money, after or before the number: (language, sign, the word).
const MONEY: &[(&str, &str, &str)] = &[
    ("tr", "₺", "lira"),
    ("tr", "TL", "lira"),
    ("hu", "Ft", "forint"),
    ("uk", "₴", "грн"),
    ("bn", "৳", "টাকা"),
    ("ne", "ने.रु.", "नेपाली रुपैयाँ"),
    ("ne", "ने. रु.", "नेपाली रुपैयाँ"),
    ("ne", "ने.रू.", "नेपाली रुपैयाँ"),
    ("ne", "ने. रू.", "नेपाली रुपैयाँ"),
    ("ne", "रु.", "रुपैयाँ"),
    // (the names: Unicode CLDR, INR)
    ("hi", "रु.", "रुपये"), ("mr", "रु.", "रुपये"), ("gu", "રૂ.", "રૂપિયા"), ("pa", "ਰੁ.", "ਰੁਪਏ"), ("ta", "ரூ.", "ரூபாய்"), ("te", "రూ.", "రూపాయలు"), ("kn", "ರೂ.", "ರೂಪಾಯಿ"), ("ml", "രൂ.", "രൂപ"),
    ("ne", "रू.", "रुपैयाँ"),
    ("ne", "रु", "रुपैयाँ"),
    ("ne", "रू", "रुपैयाँ"),
    ("kk", "₸", "теңге"),
    ("mn", "₮", "төгрөг"),
    ("ka", "₾", "ლარი"),
    ("hy", "֏", "դրամ"),
    ("hyw", "֏", "դրամ"),
    ("az", "₼", "manat"),
    ("th", "฿", "บาท"),
    ("lo", "₭", "ກີບ"),
    ("km", "៛", "រៀល"),
    ("tl", "₱", "piso"),
    ("ha", "₦", "naira"),
    ("ur", "Rs", "روپے"),
    ("ur", "₨", "روپے"),
    ("ur", "₹", "روپے"),
    ("ps", "؋", "افغانۍ"),
];

/// `R50`, the rand of South Africa: the noun, and whether the number goes before it. The nouns: the mathematics workbooks of the
/// Department of Basic Education in each language (sisebenzisa iirandi neesenti, re šomiša diranta le disente, dzirannda).
const RAND: &[(&str, &str, bool)] = &[
    ("zu", "amarandi", false), ("xh", "iirandi", false), ("nso", "diranta", false), ("st", "diranta", false), ("tn", "diranta", false), ("ve", "dzirannda", false), ("af", "rand", true),
    // N350, ₦350: the naira, its name first as the CLDR writes its sign
    ("ha", "naira", false),
];

/// The languages that say the percent word first; `{}` is the number.
const PERCENT: &[(&str, &str)] = &[
    ("sw", "asilimia {}"),
    ("tr", "%{}"),
    ("eu", "ehuneko {}"),
    ("ku", "ji sedî {}"),
    ("so", "boqolkiiba {}"),
    ("si", "සියයට {}"),
    ("kn", "ಶೇಕಡಾ {}"),
    ("om", "dhibbantaa {}"),
    ("sid", "xibbuyi {}"),
    ("ha", "kashi {} cikin ɗari"),
];

/// Is `key` (without its period) a sign of money, whose name goes behind the amount?
pub(crate) fn money(lang: Lang, key: &str) -> bool {
    MONEY.iter().any(|m| m.0 == lang.base().code() && m.1.trim_end_matches('.') == key)
}

/// Endings that Indian languages write straight after digits and say as one word with the number.
const JOINED: &[(&str, &[&str])] = &[
    ("hi", &["वाँ", "वां", "वीं", "वें", "वा", "वी", "वे"]),
    ("mr", &["वा", "वी", "वे", "व्या", "वं", "च्या", "चा", "ची", "चे", "मध्ये", "ला", "ने", "पासून", "पर्यंत", "नंतर", "पूर्वी"]),
    ("ne", &["औं", "औँ", "मा", "को", "का", "की", "ले", "देखि", "सम्म", "लाई"]),
    ("bn", &["টি", "টা", "জন", "খানা", "তম", "ই", "এর", "র", "টায়", "টার", "টে", "শে", "লা", "রা", "ঠা", "এ"]),
    ("pa", &["ਵਾਂ", "ਵੀਂ", "ਵੇਂ"]),
    ("gu", &["મો", "મી", "મું", "મા", "માં", "ના", "ની", "નો", "નું", "ને", "થી"]),
    ("as", &["ৰ", "ত", "ক", "লৈ", "ৰে", "ৰপৰা"]),
    ("ta", &["ம்", "இல்", "ல்", "இலிருந்து", "இன்", "களில்", "களின்", "க்கு", "க்குள்", "ன்", "லிருந்து", "ஐ"]),
    ("te", &["లో", "న", "కి", "కు", "లలో", "ల", "కే"]),
    ("kn", &["ರಲ್ಲಿ", "ರ", "ರಂದು", "ಕ್ಕೆ", "ಕ್ಕಿಂತ", "ರಿಂದ", "ರವರೆಗೆ"]),
    ("si", &["ක්", "කට", "කින්"]),
];

/// Endings that these languages also write after a hyphen (ta `1995-இல்`, bn `১৯৭১-এর`) or, for the ordinal, a space (ta `1995 ஆம் ஆண்டு`, om `3 ffaa`,
/// kn `1,000 ನೇ`).
const SPACED: &[(&str, &[&str])] = &[("si", &["ක්"]), ("ta", &["ஆம்", "ஆவது", "வது"]), ("kn", &["ನೇ", "ನೆಯ"]), ("om", &["ffaa", "ffaan", "ffaatti"])];

/// Ordinals that are words of their own: (language, number, ending, word).
const OWN: &[(&str, u32, &str, &str)] = &[
    ("hi", 1, "ला", "पहला"), ("hi", 1, "ली", "पहली"), ("hi", 1, "ले", "पहले"), ("hi", 2, "रा", "दूसरा"), ("hi", 2, "री", "दूसरी"), ("hi", 2, "रे", "दूसरे"),
    ("hi", 3, "रा", "तीसरा"), ("hi", 3, "री", "तीसरी"), ("hi", 3, "रे", "तीसरे"), ("hi", 4, "था", "चौथा"), ("hi", 4, "थी", "चौथी"), ("hi", 4, "थे", "चौथे"),
    ("hi", 6, "ठा", "छठा"), ("hi", 6, "ठी", "छठी"), ("hi", 6, "ठे", "छठे"),
    ("mr", 1, "ला", "पहिला"), ("mr", 1, "ली", "पहिली"), ("mr", 1, "ले", "पहिले"), ("mr", 1, "ल्या", "पहिल्या"), ("mr", 2, "रा", "दुसरा"), ("mr", 2, "री", "दुसरी"), ("mr", 2, "रे", "दुसरे"),
    ("mr", 2, "र्\u{200d}या", "दुसऱ्या"), ("mr", 2, "ऱ्या", "दुसऱ्या"), ("mr", 2, "र्या", "दुसऱ्या"), ("mr", 3, "रा", "तिसरा"), ("mr", 3, "री", "तिसरी"), ("mr", 3, "रे", "तिसरे"),
    ("mr", 3, "र्\u{200d}या", "तिसऱ्या"), ("mr", 3, "ऱ्या", "तिसऱ्या"), ("mr", 3, "र्या", "तिसऱ्या"), ("mr", 4, "था", "चौथा"), ("mr", 4, "थी", "चौथी"), ("mr", 4, "थे", "चौथे"), ("mr", 4, "थ्या", "चौथ्या"),
    ("bn", 1, "ম", "প্রথম"), ("bn", 2, "য়", "দ্বিতীয়"), ("bn", 3, "য়", "তৃতীয়"), ("bn", 4, "র্থ", "চতুর্থ"), ("bn", 5, "ম", "পঞ্চম"), ("bn", 6, "ষ্ঠ", "ষষ্ঠ"), ("bn", 7, "ম", "সপ্তম"),
    ("bn", 8, "ম", "অষ্টম"), ("bn", 9, "ম", "নবম"), ("bn", 10, "ম", "দশম"), ("bn", 1, "লা", "পয়লা"), ("bn", 2, "রা", "দোসরা"), ("bn", 3, "রা", "তেসরা"), ("bn", 4, "ঠা", "চৌঠা"), ("bn", 21, "শে", "একুশে"),
    ("pa", 1, "ਲਾ", "ਪਹਿਲਾ"), ("pa", 1, "ਲੀ", "ਪਹਿਲੀ"), ("pa", 1, "ਲੇ", "ਪਹਿਲੇ"), ("pa", 2, "ਜਾ", "ਦੂਜਾ"), ("pa", 2, "ਜੀ", "ਦੂਜੀ"), ("pa", 2, "ਜੇ", "ਦੂਜੇ"), ("pa", 3, "ਜਾ", "ਤੀਜਾ"), ("pa", 3, "ਜੀ", "ਤੀਜੀ"),
    ("pa", 3, "ਜੇ", "ਤੀਜੇ"), ("pa", 4, "ਥਾ", "ਚੌਥਾ"), ("pa", 4, "ਥੀ", "ਚੌਥੀ"), ("pa", 4, "ਥੇ", "ਚੌਥੇ"),
    ("gu", 1, "લો", "પહેલો"), ("gu", 1, "લી", "પહેલી"), ("gu", 1, "લું", "પહેલું"), ("gu", 2, "જો", "બીજો"), ("gu", 2, "જી", "બીજી"), ("gu", 2, "જું", "બીજું"), ("gu", 3, "જો", "ત્રીજો"),
    ("gu", 3, "જી", "ત્રીજી"), ("gu", 3, "જું", "ત્રીજું"), ("gu", 4, "થો", "ચોથો"), ("gu", 4, "થી", "ચોથી"), ("gu", 4, "થું", "ચોથું"),
    ("ne", 1, "लो", "पहिलो"), ("ne", 2, "रो", "दोस्रो"), ("ne", 3, "रो", "तेस्रो"), ("ne", 4, "थो", "चौथो"),
    ("ta", 1, "வது", "முதலாவது"), ("ta", 1, "ஆம்", "முதலாம்"), ("te", 1, "వ", "మొదటి"),
];

/// How a year of the second millennium is said in hundreds: (language, the word for hundred with what stands before it,
/// words after the year that show it is one).
const HUNDREDS: &[(&str, &str, &[&str])] = &[
    ("hi", " सौ", &["में", "को", "की", "के", "का", "से", "तक", "और", "ई", "ईस्वी", "तथा", "एवं"]),
    ("mr", "शे", &["मध्ये", "साली", "च्या", "चा", "ची", "चे", "पासून", "पर्यंत", "ते", "रोजी", "आणि", "व", "पूर्वी", "नंतर", "मधील"]),
    ("ne", " सय", &["मा", "को", "का", "की", "देखि", "सम्म", "लाई", "ले", "र"]),
    ("bn", " শো", &["সালে", "সালের", "সাল", "থেকে", "পর্যন্ত", "এর", "ও", "এবং", "খ্রিস্টাব্দে", "খ্রিস্টাব্দ"]),
    ("pa", " ਸੌ", &["ਵਿੱਚ", "ਵਿਚ", "ਨੂੰ", "ਦੇ", "ਦੀ", "ਦਾ", "ਤੋਂ", "ਤੱਕ", "ਅਤੇ"]),
    ("gu", "સો", &["માં", "ના", "ની", "નો", "નું", "થી", "સુધી", "અને"]),
    // (sɔː in the spelling of the reading model, src/reader.rs)
    ("ur", " سْۏ", &["میں", "کو", "کی", "کے", "کا", "سے", "تک", "اور", "ء"]),
    // (sáwa in the sounded spelling; ڤ is no letter of the model)
    ("ps", " سَٗڤَ", &["کال", "کالونو", "کې", "کښې", "کي", "د", "او", "څخه", "نه", "پورې", "م", "میلادي", "میلادی", "ميلادي", "زېږدیز", "لمریز"]),
];

/// Japanese readings of unit and currency signs after a number.
const JA: &[(&str, &str)] = &[
    ("km/h", "キロメートル毎時"), ("km²", "平方キロメートル"), ("m²", "平方メートル"), ("m³", "立方メートル"), ("km", "キロメートル"), ("cm", "センチメートル"), ("mm", "ミリメートル"), ("m", "メートル"), ("kg", "キログラム"), ("kcal", "キロカロリー"),
    ("mg", "ミリグラム"), ("g", "グラム"), ("ml", "ミリリットル"), ("mL", "ミリリットル"), ("L", "リットル"), ("l", "リットル"), ("kB", "キロバイト"), ("KB", "キロバイト"), ("MB", "メガバイト"), ("GB", "ギガバイト"),
    ("TB", "テラバイト"), ("kWh", "キロワット時"), ("kW", "キロワット"), ("MW", "メガワット"), ("kJ", "キロジュール"), ("hPa", "ヘクトパスカル"), ("kbit", "キロビット"), ("Mbit", "メガビット"), ("Gbit", "ギガビット"), ("mbar", "ミリバール"), ("bar", "バール"), ("µg", "マイクログラム"), ("ms", "ミリ秒"), ("min", "分"), ("h", "時間"), ("s", "秒"), ("€", "ユーロ"), ("$", "ドル"), ("£", "ポンド"),
];
/// Latin unit symbols in Arabic text, by the Arabic symbols its reader knows.
const AR: &[(&str, &str)] = &[
    ("km/h", "كم/س"), ("km²", "كم²"), ("m²", "م²"), ("km", "كم"), ("cm", "سم"), ("mm", "مم"), ("m", "م"), ("kg", "كغ"), ("mg", "ملغ"), ("g", "غ"), ("ml", "مل"), ("l", "لتر"), ("L", "لتر"), ("GB", "غيغابايت"), ("MB", "ميغابايت"),
];
/// Units of one letter that the Chinese pass leaves to the letters.
const ZH: &[(&str, &str)] = &[("m", "米"), ("g", "克"), ("L", "升"), ("l", "升")];

struct Pass<'a> {
    c: Cursor<'a>,
    lang: Lang,
    code: &'static str,
}

fn table<T: Copy>(t: &[(&str, T)], code: &str) -> Option<T> {
    t.iter().find(|(l, _)| *l == code).map(|x| x.1)
}

/// Is the abbreviation, as written, in the tables of this file?
pub(crate) fn knows(lang: Lang, key: &str) -> bool {
    let code = lang.base().code();
    [table(BEFORE, code), table(ANY, code)].into_iter().flatten().flatten().any(|(k, _)| *k == key) || MONEY.iter().any(|(l, k, _)| *l == code && *k == key)
}

impl Pass<'_> {
    fn starts(&self, i: usize, s: &str) -> Option<usize> {
        let mut k = i;
        for x in s.chars() {
            if self.c.at(k) != x && !(x == ' ' && self.c.sp(k)) {
                return None;
            }
            k += 1;
        }
        Some(k)
    }
    fn letter(&self, i: usize) -> bool {
        let c = self.c.at(i);
        c.is_alphabetic() || crate::text::is_script_mark(c) || c == '\u{200d}'
    }
    fn number_end(&self, i: usize) -> usize {
        let mut e = i;
        loop {
            while digit(self.c.at(e)) {
                e += 1;
            }
            if e > i && matches!(self.c.at(e), '.' | ',' | '٫' | '٬') && digit(self.c.at(e + 1)) { e += 1 } else { return e }
        }
    }
    /// The end of the word at `i`.
    fn word_end(&self, i: usize) -> usize {
        let mut e = i;
        while self.letter(e) {
            e += 1;
        }
        e
    }
    /// The end of an amount whose figures end at `e`: scale words belong to it (१० लाख, १ करोड ५० लाख).
    fn amount_end(&self, e: usize) -> usize {
        let scale = |k: usize| {
            let w = self.word_end(k + 1);
            (self.c.sp(k) && w > k + 1 && crate::num::scale_word(self.lang, &self.c.text(k + 1, w)).is_some()).then_some(w)
        };
        let mut end = e;
        for _ in 0..4 {
            let figures = if end > e && self.c.sp(end) { self.number_end(end + 1) } else { end };
            let Some(w) = scale(end).or_else(|| scale(figures)) else { break };
            end = w;
        }
        end
    }
    /// The word before the space before `i`, in lower case.
    fn before(&self, i: usize) -> String {
        let e = if i > 0 && self.c.sp(i - 1) { i - 1 } else { i };
        let a = (0..e).rev().take(24).take_while(|&k| self.letter(k)).last().unwrap_or(e);
        self.c.text(a, e).to_lowercase()
    }
    fn word(&self, n: u32) -> String {
        crate::num::cardinal(n as u128, self.lang).join(" ")
    }

    /// The whole number at `i`, with spaces between its groups of three (20 744); `None` for decimals.
    fn whole(&self, i: usize) -> Option<(u128, usize)> {
        let mut e = i;
        while self.c.at(e).is_ascii_digit() {
            e += 1;
        }
        let mut n = self.c.text(i, e);
        let head = e - i;
        while head <= 3 && n.len() < 9 && self.c.sp(e) && (1..=3).all(|k| self.c.at(e + k).is_ascii_digit()) && !self.c.at(e + 4).is_ascii_digit() {
            n.push_str(&self.c.text(e + 1, e + 4));
            e += 4;
        }
        if n.is_empty() || n.len() > 9 || self.c.at(e).is_alphanumeric() || matches!(self.c.at(e), '.' | ',' | ':' | '/' | '-') && digit(self.c.at(e + 1)) || self.c.at(e) == '%' {
            return None;
        }
        Some((n.parse().ok()?, e))
    }

    /// Zulu and Xhosa write the noun prefix before digits, `amaphoyisa angama-40`, and read both as one word with the number,
    /// angamashumi amane.
    fn concord(&self, i: usize) -> Option<(String, usize)> {
        let mut e = i;
        while self.c.at(e).is_ascii_alphabetic() {
            e += 1;
        }
        if !matches!(self.c.at(e), '-' | '‑' | '‐') || e - i > 12 {
            return None;
        }
        let head = self.c.text(i, e);
        let read = if self.code == "zu" { crate::zu::prefixed } else { crate::xh::prefixed };
        // ngama-R50: ngamarandi angamashumi amahlanu
        if self.c.at(e + 1) == 'R' && head.ends_with("ma") {
            let (n, z) = self.whole(e + 2)?;
            return Some((format!("{head}randi {}", self.counted(n)), z));
        }
        let (n, z) = self.whole(e + 1)?;
        read(&head, n).map(|w| (w, z))
    }

    /// A number after amarandi: angamashumi amahlanu.
    fn counted(&self, n: u128) -> String {
        let read = if self.code == "zu" { crate::zu::prefixed } else { crate::xh::prefixed };
        let first = crate::num::cardinal(n, self.lang).first().cloned().unwrap_or_default();
        let head = if n < 10 { "ama" } else if first.starts_with("ama") { "angama" } else if self.code == "zu" { "ayi" } else { "ali" };
        read(head, n).unwrap_or_else(|| n.to_string())
    }

    /// R50, R2 500, R3,5 miljoen.
    fn rand(&self, i: usize) -> Option<(String, usize)> {
        let (_, noun, after) = RAND.iter().find(|r| r.0 == self.code)?;
        if !(self.c.at(i) == 'R' && self.code != "ha" || self.code == "ha" && matches!(self.c.at(i), 'N' | '₦')) {
            return None;
        }
        let k = i + 1 + usize::from(self.c.at(i) != 'N' && self.c.sp(i + 1));
        if !digit(self.c.at(k)) {
            return None;
        }
        if self.code == "ha" {
            let z = self.number_end(k);
            let n = self.c.text(k, z);
            // N350m, N2.5bn: naira miliyan 350
            let scale = match self.c.text(z, self.word_end(z)).as_str() {
                "" => "",
                "m" | "M" => "miliyan ",
                "b" | "B" | "bn" => "biliyan ",
                "k" | "K" => "dubu ",
                _ => return None,
            };
            // (N95 is a mask)
            if self.c.at(i) == 'N' && scale.is_empty() && n.len() < 3 {
                return None;
            }
            return Some((format!("{noun} {scale}{n}"), self.word_end(z)));
        }
        if let Some((n, z)) = self.whole(k).filter(|_| !after) {
            // (Unisa's Xhosa course counts with amarandi: Amarandi angamakhulu amabini)
            return Some((if matches!(self.code, "zu" | "xh") { format!("amarandi {}", self.counted(n)) } else { format!("{noun} {}", self.c.text(k, z)) }, z));
        }
        if !after {
            let z = self.number_end(k);
            return Some((format!("{noun} {}", self.c.text(k, z)), z));
        }
        let mut z = self.whole(k).map_or_else(|| self.number_end(k), |w| w.1);
        if self.letter(z) {
            return None;
        }
        for scale in ["miljoen", "miljard", "biljoen", "duisend"] {
            if let Some(e) = self.starts(z + 1, scale).filter(|&e| self.c.sp(z) && !self.letter(e)) {
                z = e;
                break;
            }
        }
        Some((format!("{} {noun}", self.c.text(k, z)), z))
    }

    /// An abbreviation at `i`, at the start of a word.
    fn abbreviation(&self, i: usize) -> Option<(String, usize)> {
        for (key, w) in table(ANY, self.code).unwrap_or(&[]) {
            if let Some(e) = self.starts(i, key) {
                // 5 см.: centimetres
                if *key == "см." && (i > 0 && digit(self.c[i - 1]) || i > 1 && self.c.sp(i - 1) && digit(self.c[i - 2])) {
                    continue;
                }
                // несколько см. ниже: centimetres; подробнее см. ниже: see
                if *key == "см." && MANY_CM.contains(&self.before(i).as_str()) {
                    return Some(("сантиметров".into(), if self.c.sp(e) && self.c.at(e + 1).is_lowercase() { e } else { e - 1 }));
                }
                let name = !key.ends_with(' ') || self.c.at(e).is_uppercase();
                if name && !self.c.at(e).is_alphanumeric() || key.ends_with(' ') && name {
                    // (the period of an abbreviation at the end is also the end of the sentence)
                    return Some((w.to_string(), e - usize::from(key.ends_with('.') && self.c.at(e) == '\n')));
                }
            }
        }
        for &(_, key, w) in CENTURY.iter().filter(|x| x.0 == self.code) {
            let Some(v) = self.starts(i, key) else { continue };
            let e = (v..).find(|&k| !matches!(self.c.at(k), 'I' | 'V' | 'X')).unwrap_or(v);
            // (5 s.: seconds)
            if e > v && !self.c.at(e).is_alphanumeric() && !(i > 1 && digit(self.c.at(i - 2))) {
                return Some((w.into(), v));
            }
        }
        for (key, w) in table(BEFORE, self.code).unwrap_or(&[]) {
            if let Some(e) = self.starts(i, key) {
                let k = e + usize::from(self.c.sp(e));
                // a key without a mark needs its space (Nr 5, not a code Nr5); initials (S. 5th Avenue) have no number after
                let mark = key.ends_with(['.', ':', '№', 'º', '°']);
                // Johann S. 45 Jahre alt: the initial of a name
                let aged = self.lang == Lang::De && *key == "S." && {
                    let y = self.number_end(k);
                    self.c.sp(y) && matches!(self.c.text(y + 1, self.word_end(y + 1)).as_str(), "Jahre" | "Jahren")
                };
                if digit(self.c.at(k)) && (mark || k > e) && !aged {
                    if self.lang == Lang::Ru {
                        return Some((format!("{} ", crate::ru_case::agree(w.to_string(), &self.c, i, e)), k));
                    }
                    return Some((format!("{w} "), k));
                }
            }
        }
        None
    }

    /// What stands before or after the number at `i`.
    fn number(&self, i: usize) -> Option<(String, usize)> {
        let mut e = self.number_end(i);
        // mk 14:30 ч.: the sign of the hour stands after the minutes
        if self.code == "mk" && self.c.at(e) == ':' && digit(self.c.at(e + 1)) && digit(self.c.at(e + 2)) {
            e += 3;
        }
        let n = self.c.text(i, e);
        let k = e + usize::from(self.c.sp(e));
        let free = |k: usize| !self.c.at(k).is_alphanumeric();
        if self.c.at(k) == '%' && free(k + 1) {
            if let Some(p) = table(PERCENT, self.code) {
                // one sign for a range is said once
                let range = i > 1 && matches!(self.c.at(i - 1), '-' | '–') && digit(self.c.at(i - 2));
                if !range && !(i > 0 && self.c.at(i - 1) == '%') {
                    return Some((p.replace("{}", &n), k + 1));
                }
            }
            if self.lang == Lang::Ja && k > e {
                return Some((format!("{n}%"), k + 1));
            }
        }
        for (sign, w) in table(AFTER, self.code).unwrap_or(&[]) {
            if let Some(e2) = self.starts(k, sign).filter(|&x| free(x)) {
                // the period stays where the sentence ends
                let stop = sign.ends_with('.') && (self.c.at(e2) == '\n' || self.c.sp(e2) && self.c.at(e2 + 1).is_uppercase() && self.code != "ka");
                // mk 5 години, but 2021 година
                let many = self.code == "mk" && *sign == "год." && n.len() < 4 && (!n.ends_with('1') || n.ends_with("11"));
                return Some((format!("{n} {}", if many { "години" } else { w }), e2 - usize::from(stop)));
            }
        }
        let mut amount = None;
        for (l, sign, w) in MONEY {
            if *l == self.code {
                let z = *amount.get_or_insert_with(|| self.amount_end(e));
                if let Some(e2) = self.starts(z + usize::from(self.c.sp(z)), sign).filter(|&x| free(x)) {
                    return Some((format!("{} {w}", self.c.text(i, z)), e2));
                }
            }
        }
        let symbols = match self.lang {
            Lang::Ja => JA,
            Lang::Zh | Lang::ZhTw | Lang::Yue | Lang::Gan | Lang::Hsn | Lang::Cjy => ZH,
            l if l.ar_dialect().is_some() => AR,
            _ => &[],
        };
        for (s, w) in symbols {
            if let Some(e2) = self.starts(k, s) {
                let c = self.c.at(e2);
                if !(c.is_alphanumeric() && (c.is_ascii() || self.lang.ar_dialect().is_some()) || matches!(c, '/' | '²' | '³')) {
                    let sp = if self.lang.ar_dialect().is_some() { " " } else { "" };
                    return Some((format!("{n}{sp}{w}"), e2));
                }
            }
        }
        if self.lang == Lang::Ja {
            return self.japanese_clock(i);
        }
        if self.code == "sw" && self.c.at(e) == ':' && i >= 4 && self.c.text(i - 4, i).eq_ignore_ascii_case("saa ") {
            // saa saba na dakika arobaini na tano
            let m = self.number_end(e + 1);
            let (h, mm) = (n.parse::<u32>().ok()?, self.c.text(e + 1, m).parse::<u32>().ok()?);
            if h <= 24 && m == e + 3 && mm < 60 && mm > 0 && free(m) {
                return Some((format!("{h} na dakika {mm}"), m));
            }
        }
        // 3.5ஐ, 3.5ಕ್ಕಿಂತ, 3.5ൽ: the ending belongs to the last figure
        if let (Lang::Ta | Lang::Kn | Lang::Ml, Some((int, part)), true) = (self.lang, n.split_once('.'), self.letter(e)) {
            let w = (e..self.c.len()).find(|&k| !self.letter(k)).unwrap_or(self.c.len());
            let end = self.c.text(e, w);
            let (last, point) = (part.chars().last()?.to_digit(10)?, match self.lang { Lang::Ta => crate::ta::DECIMAL, Lang::Kn => crate::kn::DECIMAL, _ => crate::ml::DECIMAL });
            let joined = if self.lang == Lang::Ml { crate::ml::with_ending(last.into(), &end) } else if table(JOINED, self.code).is_some_and(|t| t.contains(&end.as_str())) { pass(&format!("{last}{end}"), self.lang) } else { None };
            if let (Some(joined), Ok(int)) = (joined, int.parse::<u32>()) {
                let mut out = vec![self.word(int), point.to_string()];
                out.extend(part.chars().rev().skip(1).collect::<Vec<_>>().into_iter().rev().filter_map(|c| c.to_digit(10)).map(|d| self.word(d)));
                out.push(joined);
                return Some((out.join(" "), w));
            }
        }
        // whole numbers from here on
        let plain: String = n.chars().filter_map(value).collect();
        // 1,000ನೇ: a number with its groups set off by commas
        let groups: Vec<&str> = n.split(',').collect();
        let grouped = matches!(self.lang.code(), "ta" | "te" | "kn" | "hi" | "mr" | "ne" | "bn" | "pa" | "gu")
            && groups.len() > 1
            && groups[0].chars().count() <= 3
            && groups.last().is_some_and(|g| g.chars().count() == 3)
            && groups[1..groups.len() - 1].iter().all(|g| matches!(g.chars().count(), 2 | 3))
            && !n.contains('.');
        if plain.chars().count() != e - i && !grouped {
            return None;
        }
        let v: u32 = plain.parse().ok()?;
        if let Some(y) = self.pashto_era(v, i, e) {
            return Some(y);
        }
        // the ending after a hyphen or a space
        let mut start = e;
        if !self.letter(e) && self.letter(e + 1) {
            let mut w = e + 1;
            while self.letter(w) {
                w += 1;
            }
            let x = self.c.text(e + 1, w);
            let list = |t: &[(&str, &[&str])]| table(t, self.code).is_some_and(|t| t.contains(&x.as_str()));
            if matches!(self.c.at(e), '-' | '‑' | '‐') && (list(JOINED) || list(SPACED)) || self.c.sp(e) && list(SPACED) {
                start = e + 1;
            }
        }
        let e = start;
        if self.letter(e) {
            let mut w = e;
            while self.letter(w) {
                w += 1;
            }
            let end = self.c.text(e, w);
            if let Some(o) = OWN.iter().find(|o| o.0 == self.code && o.1 == v && o.2 == end) {
                return Some((o.3.to_string(), w));
            }
            // 1978ء: the sign of the Christian era, which is not read
            if self.code == "ur" && end == "ء" && v >= 1100 {
                return self.hundreds(v, i, w, &end).map(|y| (y, w));
            }
            let c = self.word(v);
            // மூன்று + ஆவது: மூன்றாவது; రెండు + వ: రెండవ; ಎರಡು + ನೇ: ಎರಡನೇ; മൂന്ന് + ാം: മൂന്നാം
            let cut = |a: &str, x: &str| Some((format!("{}{x}", c.strip_suffix(a).unwrap_or(&c)), w));
            match (self.code, end.as_str()) {
                // ஆயிரம்: ஆயிரத்தாவது, ஆயிரத்தில்; கோடி: கோடியாவது, கோடியில்
                ("ta", x @ ("வது" | "ஆவது" | "ஆம்" | "ம்" | "இல்" | "ல்" | "இலிருந்து" | "லிருந்து" | "இன்" | "ன்" | "ஐ")) => {
                    let ending = match x {
                        "வது" | "ஆவது" => "ாவது",
                        "ஆம்" | "ம்" => "ாம்",
                        "இல்" | "ல்" => "ில்",
                        "இன்" | "ன்" => "ின்",
                        // பத்தை விட
                        "ஐ" => "ை",
                        _ => "ிலிருந்து",
                    };
                    let stem = match (c.strip_suffix('ு'), c.strip_suffix("ம்")) {
                        // நூறு: நூற்றை
                        (Some(s), _) if x == "ஐ" && s.ends_with("ூற") => format!("{s}்ற"),
                        (Some(s), _) => s.to_string(),
                        (_, Some(s)) => format!("{s}த்த"),
                        _ => format!("{c}ய"),
                    };
                    return Some((format!("{stem}{ending}"), w));
                }
                ("om", x) if x.starts_with("ffaa") => return Some((format!("{}{}", crate::om::ordinal(v as u128), &x[4..]), w)),
                ("te", "వ") => return if c.ends_with('ై') { Some((format!("{}య్యవ", &c[..c.len() - 'ై'.len_utf8()]), w)) } else if c.ends_with('ి') { cut("ి", "వ") } else { cut("ు", "వ") },
                // তেইশ: তেইশে, not শ twice
                ("bn", "শে" | "এ") if c.ends_with('শ') => return Some((format!("{c}ে"), w)),
                // ಸೊನ್ನೆಗಿಂತ, ಕೋಟಿಗಿಂತ
                ("kn", "ಕ್ಕಿಂತ") if c.ends_with(['ೆ', 'ಿ']) => return Some((format!("{c}ಗಿಂತ"), w)),
                ("kn", "ನೇ" | "ನೆಯ") => return cut("ು", &end),
                // ಐದು + ರ: ಐದರ, ಐದು + ರಲ್ಲಿ: ಐದರಲ್ಲಿ; ಸಾವಿರ + ರಲ್ಲಿ: ಸಾವಿರದಲ್ಲಿ (the oblique stem of ಸಾವಿರದ in kn.rs)
                ("kn", x) if x.starts_with('ರ') && (c.ends_with("ಸಾವಿರ") || c.ends_with("ಲಕ್ಷ")) && table(JOINED, "kn").is_some_and(|t| t.contains(&x)) => {
                    return Some((format!("{c}ದ{}", &x['ರ'.len_utf8()..]), w));
                }
                ("kn", x) if c.ends_with('ು') && table(JOINED, "kn").is_some_and(|t| t.contains(&x)) => {
                    let c = self.hundreds(v, i, w, &end).unwrap_or(c);
                    return Some((format!("{}{end}", c.strip_suffix('ು').unwrap_or(&c)), w));
                }
                ("ml", "ാം") => return cut("്", "ാം"),
                ("mr", "वा" | "वी" | "वे" | "व्या") if v > 10 => return Some((format!("{c}{}{end}", if c.ends_with(|x: char| matches!(x as u32, 0x0915..=0x0939)) && v >= 19 { "ा" } else { "" }), w)),
                ("mr", "वा" | "वी" | "वे" | "व्या") => {
                    let stem = ["", "", "", "", "", "पाच", "सहा", "सात", "आठ", "नव", "दहा"].get(v as usize).copied().unwrap_or("");
                    return (!stem.is_empty()).then(|| (format!("{stem}{end}"), w));
                }
                ("ne", "औं" | "औँ") => return Some((format!("{}ौँ", c.trim_end_matches('ा')), w)),
                _ => {}
            }
            if table(JOINED, self.code).is_some_and(|t| t.contains(&end.as_str())) {
                // (the number may be a year)
                return Some((format!("{}{end}", self.hundreds(v, i, w, &end).filter(|_| !grouped).unwrap_or(c)), w));
            }
            // hi 1995में, mr 2020मधील: the case word stays a word of its own
            return self.hundreds(v, i, w, &end).filter(|_| !grouped).map(|y| (format!("{y} {end}"), w));
        }
        if grouped { None } else { self.hundreds(v, i, e, "").map(|w| (w, e)) }
    }

    /// ۱۹۷۹م, ۱۹۷۹ م: a Pashto year with the sign of its era. م is said as the ending of the ordinal (نولس سوه نهه اويايم کال),
    /// ز and ل (the Christian and the solar year) are not read.
    fn pashto_era(&self, v: u32, i: usize, e: usize) -> Option<(String, usize)> {
        let s = e + usize::from(self.c.sp(e) || self.c.at(e) == '\u{200c}');
        // (۲۰۱۸ زکال: the word for year is often typed against the sign)
        let kal = !self.letter(s + 4) && self.starts(s + 1, "کال").is_some();
        if self.code != "ps" || !(1100..2100).contains(&v) || self.letter(s + 1) && !kal || !matches!(self.c.at(s), 'م' | 'ز' | 'ل') {
            return None;
        }
        let mut year = self.hundreds(v, i, s + 1, "م").unwrap_or_else(|| v.to_string());
        if self.c.at(s) == 'م' {
            year.push('م');
            year = self.lang.rule_file().and_then(|f| f.rules().ordinals(&year)).unwrap_or(year);
        }
        if kal {
            year.push(' ');
        }
        Some((year, s + 1))
    }

    /// 1998: उन्नीस सौ अट्ठानवे, where the text shows that the number is a year: after the name of a month, before a
    /// case word.
    fn hundreds(&self, v: u32, i: usize, e: usize, joined: &str) -> Option<String> {
        let (_, hundred, cues) = HUNDREDS.iter().find(|h| h.0 == self.code)?;
        if !(1100..2000).contains(&v) || matches!(self.c.at(e), ',' | '.' | '/' | '-') && digit(self.c.at(e + 1)) {
            return None;
        }
        let before = {
            let mut k = i;
            while k > 0 && (self.c.sp(k - 1) || self.c.at(k - 1) == ',') {
                k -= 1;
            }
            let mut a = k;
            while a > 0 && self.letter(a - 1) {
                a -= 1;
            }
            self.c.text(a, k)
        };
        let after = {
            let k = e + usize::from(self.c.at(e) == '-') + usize::from(self.c.sp(e));
            let mut b = k;
            while self.letter(b) {
                b += 1;
            }
            self.c.text(k, b)
        };
        let month = !before.is_empty() && crate::days::any_month(self.lang, &before);
        if !(month || cues.contains(&after.as_str()) || cues.contains(&joined) || matches!(before.as_str(), "सन्" | "सन" | "वर्ष" | "سال" | "سنہ" | "کال")) {
            return None;
        }
        let rest = v % 100;
        if matches!(self.code, "ur" | "ps") {
            // the number words of the rule file are in the spelling of the reading model, which must not read them again
            return Some(if rest == 0 { format!("{}{hundred}", v / 100) } else { format!("{}{hundred} {rest}", v / 100) });
        }
        let head = self.word(v / 100);
        Some(if rest == 0 { format!("{head}{hundred}") } else { format!("{head}{hundred} {}", self.word(rest)) })
    }

    /// 7:45 is 7時45分, 9:00-17:00 is 9時から17時.
    fn japanese_clock(&self, i: usize) -> Option<(String, usize)> {
        let one = |i: usize| -> Option<(String, usize)> {
            let h = self.number_end(i);
            let m = self.number_end(h + 1);
            let (a, b) = (self.c.text(i, h).parse::<u32>().ok()?, self.c.text(h + 1, m.max(h + 1)).parse::<u32>().ok()?);
            if self.c.at(h) != ':' || h - i > 2 || m != h + 3 || a > 24 || b > 59 || self.c.at(m) == ':' {
                return None;
            }
            Some((if b == 0 { format!("{a}時") } else { format!("{a}時{b}分") }, m))
        };
        let (t, e) = one(i)?;
        if matches!(self.c.at(e), '-' | '–' | '~' | '～' | '〜') {
            if let Some((u, e2)) = one(e + 1) {
                return Some((format!("{t}から{u}"), e2));
            }
        }
        Some((t, e))
    }
}

/// The century before its number (es s. XIX, it sec. XIX).
const CENTURY: &[(&str, &str, &str)] = &[("ca", "s. ", "segle "), ("es", "s. ", "siglo "), ("gl", "s. ", "século "), ("ast", "s. ", "sieglu "), ("an", "s. ", "sieglo "), ("it", "sec. ", "secolo ")];

/// The text with these in words; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let lang = if lang == Lang::ZhTw { lang } else { lang.base() };
    let code = if lang.ar_dialect().is_some() { "ar" } else if lang.code() == "pbu" { "ps" } else { lang.code() };
    let digits = text.bytes().any(|b| b.is_ascii_digit()) || !text.is_ascii() && text.chars().any(|c| !c.is_ascii() && crate::native_digit(c).is_some());
    let century = CENTURY.iter().any(|x| x.0 == code && text.contains(x.1));
    if !digits && !century && table(ANY, code).is_none_or(|t| !t.iter().any(|(k, _)| text.contains(k))) && !(lang == Lang::De && text.contains("str.")) {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let p = Pass { c: Cursor(&c), lang, code };
    let money: Vec<&(&str, &str, &str)> = MONEY.iter().filter(|m| m.0 == code).collect();
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let x = c[i];
        let prev = if i == 0 { '\n' } else { c[i - 1] };
        let start = !(prev.is_alphanumeric() && !crate::text::unspaced(prev)) && !(crate::text::is_script_mark(prev));
        let mut found = None;
        if digit(x) {
            let inside = matches!(prev, '.' | ',' | ':' | '/' | '٫' | '٬') && i > 1 && digit(c[i - 2]);
            if start && !inside {
                found = p.number(i);
            }
            if found.is_none() {
                let e = p.number_end(i).max(i + 1);
                out.extend(&c[i..e]);
                i = e;
                continue;
            }
        } else if start && !x.is_whitespace() {
            found = p.abbreviation(i).or_else(|| p.rand(i));
            if found.is_none() && matches!(code, "zu" | "xh") {
                found = p.concord(i);
            }
            // a sign before the amount: ৳499
            for m in &money {
                if found.is_none() {
                    if let Some(k) = p.starts(i, m.1).map(|k| k + usize::from(p.c.sp(k))).filter(|&k| digit(p.c.at(k))) {
                        let e = p.amount_end(p.number_end(k));
                        found = Some((format!("{} {}", p.c.text(k, e), m.2), e));
                        // रु १० लाखको: १० लाख रुपैयाँको
                        if code == "ne" && p.c.sp(e) {
                            let z = p.word_end(e + 1);
                            let w = p.c.text(e + 1, z);
                            let split = table(JOINED, code).unwrap_or(&[]).iter().find_map(|x| w.strip_suffix(x).filter(|s| crate::num::scale_word(lang, s).is_some()).map(|s| (s, *x)));
                            if let Some((scale, ending)) = split {
                                found = Some((format!("{} {scale} {}{ending}", p.c.text(k, e), m.2), z));
                            }
                        }
                    }
                }
            }
        }
        if let Some((w, e)) = found {
            out.push_str(&w);
            if p.c.at(e).is_alphanumeric() && !w.ends_with(' ') && !crate::text::unspaced(p.c.at(e)) {
                out.push(' ');
            }
            (i, changed) = (e, true);
            continue;
        }
        // Hauptstr. 5: the street
        if lang == Lang::De && x == 's' && prev.is_lowercase() && p.starts(i, "str.").is_some_and(|e| p.c.sp(e) || e >= c.len()) {
            let e = i + 4;
            out.push_str("straße");
            if e >= c.len() || p.c.at(e + 1).is_uppercase() {
                out.push('.');
            }
            (i, changed) = (e, true);
            continue;
        }
        out.push(x);
        i += 1;
    }
    changed.then_some(out)
}
