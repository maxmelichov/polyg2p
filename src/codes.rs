//! Digits that are not one quantity, and signs between numbers, written out before the numbers of a text are read:
//! telephone numbers (`06 1234567`, `+39 333 1234567`, `(11) 91234-5678`), versions, IP addresses and section numbers
//! (`2.10.3`, `192.168.0.1`, `v2.3`), sums (`5 - 3 = 2`, `3 x 4`, `10 : 2`), web and e-mail addresses.
//!
//! A telephone number is known by the word before it (`Tel.`, `电话`) or by its shape: a country calling code of ITU-T
//! E.164 after `+`, an area code in brackets or with its trunk 0 before a second group, three or more groups joined by
//! hyphens. An amount, a year, a date and a number with thousands marks never have these shapes. English and German have
//! their own passes for telephone numbers (`en_text`, `de_text`), Chinese has `zh_text`.
//!
//! How a group is said ([`Habit`]): digit by digit unless a source or the habit of the country says otherwise. Sources:
//! the telephone grammars of NeMo-text-processing (Apache-2.0; pt hi ja ko sv digits, ru hu groups as numbers, es digits or
//! two-digit numbers); Wikipedia, "National conventions for writing telephone numbers" (Danish pairs are said as numbers
//! from 00 to 99); lawlessfrench.com, "phone numbers" (French pairs). The words for the signs `. / _ - #` are the names in
//! the Unicode CLDR (common/annotations, Unicode-3.0) or the ones in NeMo's `data/electronic`.

use crate::Lang;

#[derive(Clone, Copy, PartialEq)]
enum Habit {
    /// digit by digit
    Digits,
    /// a group of two digits is a number, a longer one is said digit by digit
    Two,
    /// pairs: longer groups are cut into numbers of two digits
    Pairs,
    /// groups of two and three digits are numbers, longer ones are cut into such
    Groups,
}
use Habit::*;

struct Say {
    lang: Lang,
    habit: Habit,
    /// the names of `.`, `/`, `_`, `-` and `#` before a word; empty: the sign is not said
    signs: [&'static str; 5],
    /// minus, times, divided by; empty: the sign word the language has elsewhere, or none
    ops: [&'static str; 3],
}

const fn say(lang: Lang, habit: Habit, signs: [&'static str; 5], ops: [&'static str; 3]) -> Say {
    Say { lang, habit, signs, ops }
}

const TABLE: &[Say] = &[
    say(Lang::En, Digits, ["dot", "slash", "underscore", "dash", "hashtag"], ["minus", "times", "divided by"]),
    say(Lang::De, Digits, ["Punkt", "Schrägstrich", "Unterstrich", "Bindestrich", "Hashtag"], ["minus", "mal", "geteilt durch"]),
    say(Lang::Lb, Digits, ["Punkt", "Schréiestréch", "Ënnerstréch", "Bindestréch", "Hashtag"], ["minus", "mol", "gedeelt duerch"]),
    say(Lang::Nl, Two, ["punt", "slash", "laag streepje", "streepje", "hashtag"], ["min", "keer", "gedeeld door"]),
    say(Lang::Af, Digits, ["punt", "skuinsstreep", "onderstreep", "koppelteken", ""], ["minus", "maal", "gedeel deur"]),
    say(Lang::Da, Pairs, ["punktum", "skråstreg", "understreg", "bindestreg", "hashtag"], ["minus", "gange", "divideret med"]),
    say(Lang::Nb, Pairs, ["punktum", "skråstrek", "understrek", "bindestrek", "hashtag"], ["minus", "ganger", "delt på"]),
    say(Lang::Sv, Two, ["punkt", "snedstreck", "understreck", "bindestreck", "hashtagg"], ["minus", "gånger", "delat med"]),
    say(Lang::Fr, Pairs, ["point", "slash", "tiret bas", "tiret", "hashtag"], ["moins", "fois", "divisé par"]),
    say(Lang::Es, Two, ["punto", "barra", "guion bajo", "guion", "hashtag"], ["menos", "por", "entre"]),
    say(Lang::Ca, Two, ["punt", "barra", "guió baix", "guió", "etiqueta"], ["menys", "per", "dividit per"]),
    say(Lang::It, Two, ["punto", "barra", "trattino basso", "trattino", "hashtag"], ["meno", "per", "diviso"]),
    say(Lang::Pt, Digits, ["ponto", "barra", "sublinhado", "hífen", "hashtag"], ["menos", "vezes", "dividido por"]),
    say(Lang::Ro, Groups, ["punct", "bară oblică", "liniuță de subliniere", "cratimă", "hashtag"], ["minus", "ori", "împărțit la"]),
    say(Lang::La, Digits, ["punctum", "", "", "", ""], ["minus", "", ""]),
    say(Lang::Eo, Digits, ["punkto", "suprenstreko", "substreko", "streketo", "kradvorto"], ["minus", "foje", "dividite per"]),
    say(Lang::Pl, Groups, ["kropka", "ukośnik", "podkreślnik", "myślnik", "hasztag"], ["minus", "razy", "podzielić przez"]),
    say(Lang::Cs, Groups, ["tečka", "lomítko", "podtržítko", "pomlčka", "hashtag"], ["mínus", "krát", "děleno"]),
    say(Lang::Sk, Groups, ["bodka", "lomka", "podčiarkovník", "pomlčka", "hashtag"], ["mínus", "krát", "delené"]),
    say(Lang::Sl, Groups, ["pika", "poševnica", "podčrtaj", "vezaj", ""], ["minus", "krat", "deljeno z"]),
    say(Lang::Hr, Groups, ["točka", "kosa crta", "donja crta", "crtica", ""], ["minus", "puta", "podijeljeno s"]),
    say(Lang::Sr, Groups, ["tačka", "kosa crta", "donja crta", "crtica", "heštag"], ["minus", "puta", "podeljeno sa"]),
    say(Lang::Bs, Groups, ["tačka", "kosa crta", "donja crta", "crtica", "heštag"], ["minus", "puta", "podijeljeno sa"]),
    say(Lang::Ru, Groups, ["точка", "слэш", "нижнее подчёркивание", "дефис", "хештег"], ["минус", "умножить на", "разделить на"]),
    say(Lang::Uk, Groups, ["крапка", "слеш", "підкреслення", "дефіс", "хештег"], ["мінус", "помножити на", "поділити на"]),
    say(Lang::Be, Groups, ["кропка", "слэш", "падкрэсліванне", "злучок", "хэштэг"], ["мінус", "памножыць на", "падзяліць на"]),
    say(Lang::Bg, Groups, ["точка", "наклонена черта", "долна черта", "тире", "хаштаг"], ["минус", "по", "делено на"]),
    say(Lang::Mk, Groups, ["точка", "коса црта", "долна црта", "цртичка", "хаштаг"], ["минус", "пати", "поделено со"]),
    say(Lang::Lt, Groups, ["taškas", "pasvirasis brūkšnys", "apatinis brūkšnys", "brūkšnelis", "grotažymė"], ["minus", "kart", "padalyta iš"]),
    say(Lang::Lv, Groups, ["punkts", "slīpsvītra", "pasvītra", "defise", "tēmturis"], ["mīnus", "reiz", "dalīts ar"]),
    say(Lang::Et, Two, ["punkt", "kaldkriips", "alakriips", "sidekriips", ""], ["miinus", "korda", "jagatud"]),
    say(Lang::Fi, Two, ["piste", "kauttaviiva", "alaviiva", "väliviiva", ""], ["miinus", "kertaa", "jaettuna"]),
    say(Lang::Hu, Groups, ["pont", "perjel", "aláhúzás", "kötőjel", ""], ["mínusz", "", "osztva"]),
    say(Lang::El, Groups, ["τελεία", "κάθετος", "κάτω παύλα", "παύλα", "χάσταγκ"], ["μείον", "επί", "διά"]),
    say(Lang::Sq, Groups, ["pikë", "", "", "", ""], ["minus", "herë", "pjesëtuar me"]),
    say(Lang::Tr, Groups, ["nokta", "eğik çizgi", "alt çizgi", "tire", "heştek"], ["eksi", "çarpı", "bölü"]),
    say(Lang::Az, Groups, ["nöqtə", "sleş", "alt xətt", "defis", "heşteq"], ["minus", "vurma", "bölmə"]),
    say(Lang::Uz, Groups, ["nuqta", "", "", "", "heshteg"], ["minus", "koʻpaytirish", "boʻlish"]),
    say(Lang::Kk, Groups, ["нүкте", "", "", "", "хэштег"], ["минус", "көбейту", "бөлу"]),
    say(Lang::Mn, Groups, ["цэг", "", "", "", ""], ["хасах", "үржих", "хуваах"]),
    say(Lang::Hy, Groups, ["կետ", "", "", "", "հեշթեգ"], ["հանած", "բազմապատկած", "բաժանած"]),
    say(Lang::Hyw, Groups, ["կետ", "", "", "", ""], ["հանած", "բազմապատկած", "բաժանած"]),
    say(Lang::Ka, Groups, ["წერტილი", "", "", "", "ჰეშთეგი"], ["მინუს", "გამრავლებული", "გაყოფილი"]),
    say(Lang::Hi, Digits, ["डॉट", "स्लैश", "अंडरस्कोर", "हाइफ़न", "हैशटैग"], ["माइनस", "गुणा", "भाग"]),
    say(Lang::Mr, Digits, ["डॉट", "स्लॅश", "अंडरस्कोर", "हायफन", "हॅशटॅग"], ["वजा", "गुणिले", "भागिले"]),
    say(Lang::Ne, Digits, ["डट", "स्ल्यास", "अन्डरस्कोर", "हाइफन", "ह्यासट्याग"], ["घटाउ", "गुणा", "भाग"]),
    say(Lang::Bn, Digits, ["ডট", "স্ল্যাশ", "আন্ডারস্কোর", "হাইফেন", "হ্যাশট্যাগ"], ["বিয়োগ", "গুণ", "ভাগ"]),
    say(Lang::Pa, Digits, ["ਡਾਟ", "ਸਲੈਸ਼", "ਅੰਡਰਸਕੋਰ", "ਹਾਈਫਨ", "ਹੈਸ਼ਟੈਗ"], ["ਘਟਾਓ", "ਗੁਣਾ", "ਭਾਗ"]),
    say(Lang::Gu, Digits, ["ડોટ", "સ્લેશ", "અંડરસ્કોર", "હાઇફન", "હેશટેગ"], ["ઓછા", "ગુણ્યા", "ભાગ્યા"]),
    say(Lang::Ta, Digits, ["புள்ளி", "ஸ்லாஷ்", "அடிக்கோடு", "ஹைபன்", "ஹேஷ்டேக்"], ["கழித்தல்", "பெருக்கல்", "வகுத்தல்"]),
    say(Lang::Te, Digits, ["డాట్", "స్లాష్", "అండర్‌స్కోర్", "హైఫన్", "హ్యాష్‌ట్యాగ్"], ["మైనస్", "ఇంటూ", "భాగించు"]),
    say(Lang::Kn, Digits, ["ಡಾಟ್", "ಸ್ಲ್ಯಾಶ್", "ಅಂಡರ್‌ಸ್ಕೋರ್", "ಹೈಫನ್", "ಹ್ಯಾಶ್‌ಟ್ಯಾಗ್"], ["ಕಳೆ", "ಗುಣಿಸು", "ಭಾಗಿಸು"]),
    say(Lang::Ml, Digits, ["ഡോട്ട്", "സ്ലാഷ്", "അണ്ടർസ്കോർ", "ഹൈഫൻ", "ഹാഷ്ടാഗ്"], ["മൈനസ്", "ഗുണം", "ഹരണം"]),
    say(Lang::Si, Digits, ["තිත", "ස්ලෑෂ්", "", "", ""], ["ඍණ", "ගුණ කිරීම", "බෙදීම"]),
    say(Lang::Ar, Digits, ["نُقْطَة", "شَرْطَة مَائِلَة", "شَرْطَة سُفْلِيَّة", "شَرْطَة", "هَاشْتَاغ"], ["نَاقِص", "ضَرْب", "تَقْسِيم"]),
    say(Lang::Am, Digits, ["ነጥብ", "", "", "", ""], ["ሲቀነስ", "ሲባዛ", "ሲካፈል"]),
    say(Lang::Ti, Digits, ["ነጥቢ", "", "", "", ""], ["ምጉዳል", "ምርባሕ", "ምምቃል"]),
    say(Lang::Sw, Digits, ["nukta", "mkwaju", "mstari wa chini", "kistariungio", ""], ["kutoa", "mara", "kugawanya kwa"]),
    say(Lang::Ha, Digits, ["ɗigo", "", "", "", ""], ["ɗebe", "sau", "raba da"]),
    say(Lang::Zu, Digits, ["ichashazi", "", "", "", ""], ["", "ukuphindaphinda", "ukuhlukanisa"]),
    say(Lang::Xh, Digits, ["ichaphaza", "", "", "", ""], ["", "", ""]),
    say(Lang::Rw, Digits, ["akadomo", "", "", "", ""], ["", "", ""]),
    say(Lang::Sn, Digits, ["ponti", "", "", "", ""], ["", "", ""]),
    say(Lang::Om, Digits, ["tuqaa", "", "", "", ""], ["", "", ""]),
    say(Lang::Id, Digits, ["titik", "garis miring", "garis bawah", "strip", "tagar"], ["kurang", "kali", "dibagi"]),
    say(Lang::Ms, Digits, ["titik", "garis miring", "garis bawah", "sempang", "tanda pagar"], ["tolak", "darab", "bahagi"]),
    say(Lang::Tl, Digits, ["tuldok", "slash", "underscore", "gitling", "hashtag"], ["minus", "beses", "hinati sa"]),
    say(Lang::Vi, Digits, ["chấm", "gạch chéo", "gạch dưới", "gạch ngang", ""], ["trừ", "nhân", "chia"]),
    say(Lang::Th, Digits, ["จุด", "ทับ", "ขีดล่าง", "ขีด", "แฮชแท็ก"], ["ลบ", "คูณ", "หาร"]),
    say(Lang::Lo, Digits, ["ຈຸດ", "", "", "", ""], ["ລົບ", "ຄູນ", "ຫານ"]),
    say(Lang::My, Digits, ["ဒေါ့", "", "", "", ""], ["အနုတ်", "အမြှောက်", "အစား"]),
    say(Lang::Km, Digits, ["ចុច", "", "", "", ""], ["ដក", "គុណ", "ចែក"]),
    say(Lang::Ko, Digits, ["점", "슬래시", "언더바", "하이픈", "해시태그"], ["빼기", "곱하기", "나누기"]),
    say(Lang::Ja, Digits, ["ドット", "スラッシュ", "アンダーバー", "ハイフン", "ハッシュタグ"], ["ひく", "×", "÷"]),
    say(Lang::Zh, Digits, ["", "", "", "", ""], ["减", "乘", "除以"]),
    say(Lang::ZhTw, Digits, ["", "", "", "", ""], ["減", "乘", "除以"]),
    say(Lang::Yue, Digits, ["", "", "", "", ""], ["減", "乘", "除以"]),
];

const DOT: usize = 0;
const SLASH: usize = 1;
const UNDER: usize = 2;
const DASH: usize = 3;
const HASH: usize = 4;
const TIMES: usize = 1;
const OVER: usize = 2;

/// Words before a telephone number, small letters, in the languages the package reads.
const PHONE: &[&str] = &[
    "tel", "telefon", "telefonu", "telefonnummer", "telefonnr", "phone", "telephone", "fon", "fax", "telefax", "faks", "mobil", "mobile", "mobiel", "mobilnummer", "handy", "gsm", "whatsapp",
    "hotline", "tlf", "tfn", "mob", "teléfono", "telefono", "telefone", "telèfon", "telemóvel", "celular", "móvil", "mòbil", "cellulare", "téléphone", "tél", "portable", "telefoon", "telefoonnummer",
    "telefoni", "puhelin", "puh", "sími", "telefonas", "telefons", "telefonszám", "telefón", "numer telefonu", "telepon", "telp", "sđt", "đt", "điện thoại", "simu", "tālrunis", "tālr",
    "тел", "телефон", "телефону", "телефона", "телефони", "факс", "моб", "τηλ", "τηλέφωνο", "κινητό", "φαξ", "հեռ", "հեռախոս", "ტელ", "ტელეფონი",
    "فون", "تلفن", "تلفون", "هاتف", "الهاتف", "جوال", "الجوال", "موبايل", "موبائل", "موبایل", "ٹیلیفون", "فاكس", "واتساب",
    "फ़ोन", "फोन", "मोबाइल", "मोबाईल", "टेलीफ़ोन", "दूरध्वनी", "ফোন", "মোবাইল", "টেলিফোন", "ਫ਼ੋਨ", "ਫੋਨ", "ਮੋਬਾਈਲ", "ફોન", "મોબાઇલ", "மொபைல்", "தொலைபேசி", "போன்",
    "ఫోన్", "మొబైల్", "ಫೋನ್", "ಮೊಬೈಲ್", "ഫോൺ", "മൊബൈൽ", "දුරකථන", "โทร", "โทรศัพท์", "ໂທ", "ໂທລະສັບ", "ទូរស័ព្ទ", "ဖုန်း", "ስልክ", "전화", "전화번호", "휴대폰", "電話", "電話番号", "携帯", "утас",
];

/// Words before the number of a version, a chapter, a table: there the point is a point in every language.
const NUMBERED: &[&str] = &[
    "v", "ver", "version", "versión", "versão", "versione", "versie", "wersja", "wersji", "wersję", "verze", "verzi", "verzia", "verzii", "verzió", "versio", "versjon", "versiune", "versiunea", "versió", "verzija",
    "версия", "версии", "версию", "версія", "версії", "версію", "версија", "верзија", "sürüm", "έκδοση", "phiên bản", "versi", "संस्करण", "वर्जन", "সংস্করণ", "الإصدار", "إصدار", "نسخة",
    "kapitel", "abschnitt", "ziffer", "tabelle", "abbildung", "chapitre", "section", "paragraphe", "tableau", "figure", "capítulo", "sección", "apartado", "tabla", "figura", "capitolo", "sezione",
    "paragrafo", "tabella", "seção", "secção", "tabela", "hoofdstuk", "paragraaf", "tabel", "figuur", "rozdział", "rozdziale", "rozdziału", "tabeli", "rysunek", "podrozdział", "глава", "главе", "главы", "раздел", "разделе",
    "раздела", "пункт", "пункте", "таблица", "таблице", "рисунок", "рисунке", "розділ", "розділі", "таблиця", "таблиці", "kapitola", "kapitole", "tabulka", "tabulce", "tabuľka", "obrázek", "avsnitt", "tabell",
    "afsnit", "kapittel", "luku", "taulukko", "kuva", "bölüm", "tablo", "şekil", "capitolul", "secțiunea", "tabelul", "κεφάλαιο", "ενότητα", "πίνακας", "bab", "chương", "mục", "phần", "bảng", "hình", "điều",
];

/// The country calling codes of ITU-T E.164: 1 and 7, these of two digits; every other code has three.
const CC2: &[u8] = &[
    20, 27, 30, 31, 32, 33, 34, 36, 39, 40, 41, 43, 44, 45, 46, 47, 48, 49, 51, 52, 53, 54, 55, 56, 57, 58, 60, 61, 62, 63, 64, 65, 66, 81, 82, 84, 86, 90, 91, 92, 93, 94, 95, 98,
];
/// The first two digits of the codes of three.
const CC3: &[u8] = &[21, 22, 23, 24, 25, 26, 29, 35, 37, 38, 42, 50, 59, 67, 68, 69, 80, 85, 87, 88, 96, 97, 99];

/// The length of the country code that starts `d`.
fn country_code(d: &str) -> Option<usize> {
    if d.starts_with(['1', '7']) {
        return Some(1);
    }
    let two: u8 = d.get(..2)?.parse().ok()?;
    if CC2.contains(&two) { Some(2) } else { (CC3.contains(&two) && d.len() >= 3).then_some(3) }
}

struct Pass<'a> {
    c: &'a [char],
    lang: Lang,
    say: Option<&'static Say>,
}

fn joined(ws: Vec<String>) -> String {
    ws.join(" ")
}

impl Pass<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or('\n')
    }
    fn back(&self, i: usize) -> char {
        i.checked_sub(1).map_or('\n', |k| self.c[k])
    }
    fn dig(&self, i: usize) -> bool {
        self.c.get(i).is_some_and(|&c| value(c).is_some())
    }
    fn run(&self, i: usize) -> usize {
        i + self.c.get(i..).map_or(0, |r| r.iter().take_while(|&&c| value(c).is_some()).count())
    }
    fn digits(&self, a: usize, b: usize) -> String {
        self.c[a..b].iter().filter_map(|&c| value(c)).collect()
    }
    fn sp(&self, i: usize) -> bool {
        matches!(self.at(i), ' ' | '\u{a0}' | '\u{202f}')
    }

    fn han(&self) -> bool {
        matches!(self.lang, Lang::Zh | Lang::ZhTw | Lang::Yue)
    }

    /// What stands between two words of the language.
    fn space(&self) -> &'static str {
        if self.han() || self.lang == Lang::Ja { "" } else { " " }
    }

    /// The words of a number, or the number itself where the reader of digits says more than the words can carry
    /// (German compound marks) and in the rule files, whose number words are written for their own rules.
    fn number(&self, n: &str) -> String {
        let own = match self.lang {
            Lang::De | Lang::Rules(_) | Lang::Ja | Lang::Zh | Lang::ZhTw | Lang::Yue => None,
            Lang::Ru => n.parse().ok().map(crate::ru::cardinal),
            l => n.parse().ok().map(|v| crate::num::cardinal(v, l)),
        };
        own.map_or_else(|| n.to_string(), joined)
    }

    fn each(&self, d: &str) -> String {
        if self.lang == Lang::Ko {
            // one word per group: 공일공
            return d.bytes().map(|b| ["공", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"][(b - b'0') as usize]).collect();
        }
        if self.han() {
            // (幺 for 1 on the mainland)
            let one = if self.lang == Lang::Zh { "幺" } else { "一" };
            return d.bytes().map(|b| ["零", one, "二", "三", "四", "五", "六", "七", "八", "九"][(b - b'0') as usize]).collect();
        }
        if self.lang == Lang::Ja {
            // the engine reads the digits of groups with hyphens one by one
            return d.to_string();
        }
        d.chars().map(|x| self.number(&x.to_string())).collect::<Vec<_>>().join(" ")
    }

    /// A number whose leading zeros are said.
    fn zeros(&self, d: &str) -> String {
        let r = d.trim_start_matches('0');
        let z = &d[..d.len() - r.len()];
        match (z.is_empty(), r.is_empty()) {
            (true, _) => self.number(r),
            (_, true) => self.each(z),
            _ => format!("{} {}", self.each(z), self.number(r)),
        }
    }

    fn cut(&self, d: &str, sizes: &[usize]) -> String {
        let mut k = 0;
        sizes.iter().map(|n| { k += n; self.zeros(&d[k - n..k]) }).collect::<Vec<_>>().join(" ")
    }

    /// One group of a telephone number.
    fn group(&self, d: &str) -> String {
        let habit = self.say.map_or(Digits, |s| s.habit);
        let n = d.len();
        match habit {
            Digits => self.each(d),
            Two if n <= 2 => self.zeros(d),
            Two => self.each(d),
            Pairs if n <= 2 || n == 3 && self.lang == Lang::Fr => self.zeros(d),
            Pairs if n == 3 => self.each(d),
            Pairs if n % 2 == 0 => self.cut(d, &vec![2; n / 2]),
            Pairs => format!("{} {}", self.group(&d[..3]), self.group(&d[3..])),
            Groups => {
                let r = d.trim_start_matches('0');
                let z = n - r.len();
                let sizes: &[usize] = match r.len() {
                    0 => return self.each(d),
                    1..=3 => return self.zeros(d),
                    4 => &[2, 2],
                    5 => &[3, 2],
                    6 => &[3, 3],
                    7 => &[3, 2, 2],
                    8 => &[2, 2, 2, 2],
                    9 => &[3, 3, 3],
                    10 => &[3, 3, 2, 2],
                    11 => &[1, 3, 3, 2, 2],
                    _ => return self.each(d),
                };
                let t = self.cut(r, sizes);
                if z > 0 { format!("{} {t}", self.each(&d[..z])) } else { t }
            }
        }
    }

    /// The word before `i` in small letters, and whether a period or a colon stands between them.
    fn word_before(&self, i: usize) -> (String, bool, usize) {
        let mut k = i;
        while k > 0 && (self.sp(k - 1) || matches!(self.c[k - 1], '(' | '+')) {
            k -= 1;
        }
        let mark = k > 0 && matches!(self.c[k - 1], '.' | ':' | '：');
        while k > 0 && (self.sp(k - 1) || matches!(self.c[k - 1], '.' | ':' | '：')) {
            k -= 1;
        }
        let letter = |c: char| c.is_alphabetic() || crate::text::is_script_mark(c);
        let from = (0..k).rev().take(24).take_while(|&j| letter(self.c[j])).last().unwrap_or(k);
        (self.c[from..k].iter().flat_map(|c| c.to_lowercase()).collect(), mark, from)
    }

    /// 2: a word that only a telephone number follows, with its period or colon; 1: the word alone; 0: none.
    fn label(&self, i: usize) -> u8 {
        let (mut w, mark, from) = self.word_before(i);
        if w.is_empty() {
            return 0;
        }
        // Tel. nr 123, phone number 123, số điện thoại
        if matches!(w.as_str(), "nr" | "no" | "number" | "numero" | "número" | "numéro" | "nummer" | "номер" | "नंबर" | "নম্বর" | "번호" | "thoại") {
            let (p, _, _) = self.word_before(from);
            w = if w == "thoại" { format!("{p} {w}") } else { p };
        }
        if PHONE.contains(&w.as_str()) { 1 + u8::from(mark) } else { 0 }
    }

    /// Does the text at `i` go on as something that is counted or priced?
    fn quantity_after(&self, i: usize) -> bool {
        let k = i + usize::from(self.sp(i));
        matches!(self.at(k), '%' | '°' | '€' | '$' | '£' | '¥' | '₽' | '₹' | '₺' | '₴' | '₩' | '฿' | '₫' | '₪' | '×')
    }

    fn date(g: &[String]) -> bool {
        let v = |s: &String| s.parse::<u32>().unwrap_or(9999);
        let dm = |d: &String, m: &String| d.len() <= 2 && m.len() <= 2 && (1..=31).contains(&v(d)) && (1..=31).contains(&v(m)) && v(d).min(v(m)) <= 12;
        match g {
            [y, m, d] if y.len() == 4 => (1000..=2999).contains(&v(y)) && dm(d, m),
            [d, m, y] if y.len() == 4 => (1000..=2999).contains(&v(y)) && dm(d, m),
            _ => false,
        }
    }

    fn phone(&self, i: usize) -> Option<(String, usize)> {
        let plus = self.at(i) == '+';
        let mut k = i + usize::from(plus);
        let mut g: Vec<String> = Vec::new();
        let mut seps = String::new();
        let (mut end, mut open1) = (k, false);
        loop {
            let open = self.at(k) == '(';
            let a = k + usize::from(open);
            let e = self.run(a);
            if e == a || open && self.at(e) != ')' {
                break;
            }
            if g.iter().map(String::len).sum::<usize>() + (e - a) > 15 {
                // more digits than any telephone number has
                return None;
            }
            open1 |= open && g.is_empty();
            g.push(self.digits(a, e));
            end = e + usize::from(open);
            k = end;
            let sp = self.sp(k);
            k += usize::from(sp);
            let mark = match self.at(k) {
                m @ ('-' | '–' | '\u{2011}' | '/') => Some(m),
                '.' if !sp => Some('.'),
                _ => None,
            };
            if let Some(m) = mark {
                k += 1 + usize::from(sp && self.sp(k + 1));
                seps.push(if m == '/' || m == '.' { m } else { '-' });
            } else {
                seps.push(' ');
            }
        }
        let first = g.first()?.clone();
        seps.truncate(seps.chars().take(g.len() - 1).map(char::len_utf8).sum());
        let lens: Vec<usize> = g.iter().map(String::len).collect();
        let total: usize = lens.iter().sum();
        let after = self.at(end);
        if after.is_alphabetic() || matches!(after, ',' | '.' | ':' | '/' | '-') && self.dig(end + 1) || self.quantity_after(end) {
            return None;
        }
        // the tail of a number or of a list
        let tail = i >= 2 && self.sp(i - 1) && value(self.c[i - 2]).is_some();
        let all = |s: char| seps.chars().all(|c| c == s);
        let thousands = g.len() > 1 && (1..=3).contains(&lens[0]) && lens[1..].iter().all(|&n| n == 3) && (all(' ') || all('.'));
        let date = Self::date(&g);
        let label = self.label(i);
        let shape = || -> bool {
            if tail || date {
                return false;
            }
            if plus {
                let cc = country_code(&first);
                return (8..=15).contains(&total) && !(thousands && total < 10) && if g.len() == 1 { cc.is_some() && total >= 10 } else { cc == Some(first.len()) || first.len() > 4 && cc.is_some() };
            }
            if g.len() < 2 {
                // French says the ten digits of a number in pairs
                return self.lang == Lang::Fr && first.len() == 10 && first.starts_with('0');
            }
            // 8 (495) 123-45-67
            let ru = g.len() >= 3 && matches!(first.as_str(), "8" | "1" | "0") && self.at(i + 1 + usize::from(self.sp(i + 1))) == '(' && (8..=12).contains(&total);
            if open1 {
                let year = first.len() == 4 && !first.starts_with('0');
                return !year && first.len() <= 5 && lens[1] >= 2 && (if first.starts_with('0') { 7 } else { 8 }..=13).contains(&total);
            }
            // (1939-1945-1950: years)
            let years = g.iter().all(|x| x.len() == 4 && ("1000"..="2199").contains(&x.as_str()));
            let hyphens = g.len() >= 3 && all('-') && (7..=13).contains(&total) && !years;
            // 11 91234-5678, 8 800 555-35-35
            let last = g.len() >= 3 && seps.ends_with('-') && (10..=11).contains(&total) && lens[1..].iter().all(|&n| n >= 2);
            let turkish = lens == [3, 3, 2, 2] || lens == [1, 3, 3, 2, 2];
            let brazil = self.lang == Lang::Pt && all('-') && (lens == [5, 4] || lens == [4, 4] && first.as_str() > "2100");
            // ten digits of an Indian mobile telephone, 98765 43210; an Italian one, 333 1234567
            let india = lens == [5, 5] && first.as_str() >= "6" && matches!(self.lang, Lang::Hi | Lang::Mr | Lang::Ne | Lang::Pa | Lang::Gu | Lang::Bn | Lang::Ta | Lang::Te | Lang::Kn | Lang::Ml);
            let italy = self.lang == Lang::It && first.starts_with('3') && matches!(lens.as_slice(), [3, 6 | 7] | [3, 3, 4]);
            let zero = first.starts_with('0') && (7..=13).contains(&total) && !(first.starts_with("00") && total < 10) && match lens.as_slice() {
                [1, r @ ..] => r.len() >= 2 && r[0] >= 2 && total >= 9,
                [2, 2, 2, 2] => false,
                r if r.iter().all(|&n| n == 2) => total == 10,
                [a, b] => (seps != "." || *a >= 3) && (*b >= 5 || *a >= 3 && *b >= 4 || *a >= 4),
                _ => true,
            };
            ru || hyphens || last || turkish || brazil || india || italy || zero
        };
        let round = first.ends_with("000");
        let ok = match label {
            2 => total >= 3 && !date,
            1 => (total >= 6 && !(g.len() == 1 && round) || first.starts_with('0') && total >= 4) && !date,
            _ => false,
        } || shape();
        if !ok {
            return None;
        }
        let mut out: Vec<String> = Vec::new();
        if plus {
            out.push(self.plus());
            // +393331234567: the code is a group of its own
            let n = country_code(&first).unwrap_or(first.len()).min(first.len());
            out.push(if self.say.is_some_and(|s| s.habit != Digits) { self.zeros(&first[..n]) } else { self.each(&first[..n]) });
            if n < first.len() {
                out.push(self.group(&first[n..]));
            }
            g.remove(0);
        }
        out.extend(g.iter().map(|x| self.group(x)));
        if self.lang == Lang::Ja {
            let sign = if plus { out.remove(0) } else { String::new() };
            return Some((sign + &out.join("-"), end));
        }
        Some((out.join(self.space()), end))
    }

    /// The sign itself where the language has a word for it, which its symbol table says.
    fn plus(&self) -> String {
        match self.lang.base() {
            Lang::Hy | Lang::Hyw => "պլյուս".into(),
            Lang::Tl => "plus".into(),
            Lang::Am | Lang::Ti => "ፕላስ".into(),
            Lang::Ru => "плюс".into(),
            Lang::Ja => "プラス".into(),
            Lang::Zh | Lang::Yue => "加".into(),
            l if l.ar_dialect().is_some() => "زَائِد".into(),
            _ => "+".into(),
        }
    }

    /// `2.10.3`, `192.168.0.1`: three or more numbers with points between them; two after the word for a version or a chapter.
    fn dotted(&self, i: usize) -> Option<(String, usize)> {
        let mut g: Vec<String> = Vec::new();
        let mut k = i;
        let end = loop {
            let e = self.run(k);
            if e == k {
                return None;
            }
            g.push(self.digits(k, e));
            if self.at(e) == '.' && self.dig(e + 1) { k = e + 1 } else { break e };
        };
        if g.len() < 2 || matches!(self.at(end), ',' | ':' | '/' | '%') && self.dig(end + 1) || self.quantity_after(end) {
            return None;
        }
        let glued = matches!(self.back(i), 'v' | 'V');
        let v = |s: &str| s.parse::<u32>().unwrap_or(999);
        // `12.34.;`: a period before another mark ends no sentence (12.3.; is a day)
        let trail = self.at(end) == '.' && matches!(self.at(end + 1), ',' | ';' | ':' | ')') && !(g.len() == 2 && (1..=31).contains(&v(&g[0])) && (1..=12).contains(&v(&g[1])));
        let numbered = glued || trail || NUMBERED.contains(&self.word_before(i).0.as_str());
        let threes = g[0].len() <= 3 && !g[0].starts_with('0') && g[1..].iter().all(|x| x.len() == 3);
        let address = g.len() == 4 && g.iter().all(|x| x.parse::<u32>().is_ok_and(|v| v <= 255));
        // 12.05.24, 3.11.24
        let short_date = g.len() == 3 && !numbered && g[2].len() == 2 && (1..=31).contains(&v(&g[0])) && (1..=12).contains(&v(&g[1])) && g[0].len() <= 2 && g[1].len() <= 2;
        // (English versions and addresses: en_text)
        if g.len() < 3 && !numbered || threes && !address || Self::date(&g) || short_date || g.len() == 5 && g.iter().all(|x| x.len() == 2) {
            return None;
        }
        let dot = self.dot();
        let words: Vec<String> = g.iter().map(|x| if x.len() > 3 || x.len() > 1 && x.starts_with('0') { self.each(x) } else { self.number(x) }).collect();
        Some((words.join(&if self.lang == Lang::Ja { "点".to_string() } else if dot.is_empty() { " ".to_string() } else { format!(" {dot} ") }), end + usize::from(trail)))
    }

    fn sign(&self, k: usize) -> &'static str {
        self.say.map_or("", |s| s.signs[k])
    }

    fn dot(&self) -> &'static str {
        match self.lang.rule_file() {
            Some(e) => e.rules().dot(),
            None => self.sign(DOT),
        }
    }

    fn op(&self, k: usize) -> &'static str {
        if let Some(e) = self.lang.rule_file() {
            let r = e.rules();
            return match k {
                TIMES => r.measures.as_ref().map_or("", |m| m.times),
                OVER => r.over,
                _ => r.minus.unwrap_or(""),
            };
        }
        match self.say.map_or("", |s| s.ops[k]) {
            "" if k == 0 => crate::text::minus_word(self.lang).unwrap_or(""),
            w => w,
        }
    }

    /// The number at `i`: digits, with a decimal part.
    fn operand(&self, i: usize) -> Option<usize> {
        let e = self.run(i);
        if e == i {
            return None;
        }
        let e = if matches!(self.at(e), '.' | ',') && self.dig(e + 1) { self.run(e + 1) } else { e };
        let next = self.at(e);
        (!(next.is_alphanumeric() && !matches!(next, 'x' | 'X' | 'х')) && !(matches!(next, '.' | ',' | '/') && self.dig(e + 1))).then_some(e)
    }

    /// A sum from its first number on: the operators and where the last number ends.
    fn sum(&self, i: usize) -> Option<(String, usize)> {
        #[derive(PartialEq, Clone, Copy)]
        enum Op { Plus, Minus, Hyphen, Times, Over, Colon, Slash, Equal }
        let mut nums = vec![(i, self.operand(i)?)];
        let mut ops: Vec<(Op, bool)> = Vec::new();
        loop {
            let e = nums.last()?.1;
            let sp = self.sp(e);
            let o = e + usize::from(sp);
            let op = match self.at(o) {
                '+' => Op::Plus,
                '\u{2212}' => Op::Minus,
                '-' | '–' => Op::Hyphen,
                '×' | '*' | '·' | '⋅' | '∙' => Op::Times,
                'x' | 'X' | 'х' => Op::Times,
                '÷' => Op::Over,
                ':' => Op::Colon,
                '/' => Op::Slash,
                '=' => Op::Equal,
                _ => break,
            };
            let a = o + 1 + usize::from(sp && self.sp(o + 1));
            // (`3 -4`, `3 x4`: not a sum) 0x10 is a hexadecimal number
            if sp != self.sp(o + 1) || !self.dig(a) || matches!(self.at(o), 'x' | 'X') && !sp && self.digits(nums.last()?.0, e) == "0" {
                break;
            }
            let Some(e2) = self.operand(a) else { break };
            ops.push((op, sp));
            nums.push((a, e2));
        }
        // `= ?` after the last number
        let last = nums.last()?.1;
        let open = self.at(last + usize::from(self.sp(last))) == '=';
        let equal = open || ops.iter().any(|o| o.0 == Op::Equal);
        // two signs that these languages have no symbol word for: Unicode CLDR (common/annotations)
        let (plus, equals) = match self.lang {
            Lang::Am => ("ሲደመር", "እኩል"),
            Lang::Ti => ("ምድማር", "ልክዕ"),
            Lang::Ja => ("", "は"),
            _ => ("", ""),
        };
        if ops.iter().all(|o| matches!(o.0, Op::Plus | Op::Equal)) && equals.is_empty() {
            return None;
        }
        let after_equal = (0..i).rev().find(|&k| !self.sp(k)).is_some_and(|k| self.c[k] == '=');
        let equal = equal || after_equal;
        let sure = equal || ops.iter().any(|o| matches!(o.0, Op::Plus | Op::Over));
        // nothing but the sum between two stops
        let bare = {
            let b = (0..i).rev().find(|&k| !self.sp(k)).map(|k| self.c[k]);
            let mut k = last;
            while self.sp(k) {
                k += 1;
            }
            b.is_none_or(|c| matches!(c, '.' | '!' | '?' | ';' | '\n' | '(')) && (k >= self.c.len() || matches!(self.at(k), '.' | ',' | '!' | '?' | ';' | '\n' | ')'))
        };
        let val = |k: usize| self.digits(nums[k].0, self.run(nums[k].0)).parse::<u128>().unwrap_or(0);
        let mut out = String::new();
        let mut changed = false;
        // the last number may have a unit, which reads digits
        let unit = {
            let k = last + usize::from(self.sp(last));
            self.at(k).is_alphabetic() || matches!(self.at(k), '%' | '°') || self.quantity_after(last)
        };
        let words = |k: usize, op: Option<Op>| -> String {
            let (a, b) = nums[k];
            let t: String = self.c[a..b].iter().collect();
            let plain = b - a <= 9 && self.run(a) == b && (b - a == 1 || !t.starts_with('0')) && !(unit && b == last);
            if !plain { t } else { self.after_op(&self.digits(a, b), op == Some(Op::Times), op == Some(Op::Over)) }
        };
        let mut done = nums[0].1;
        for (k, &(op, sp)) in ops.iter().enumerate() {
            let two = ops.len() == 1;
            let w = match op {
                Op::Plus => plus,
                Op::Equal => equals,
                Op::Minus => self.op(0),
                Op::Hyphen if sure || sp && bare && two && val(k) > val(k + 1) => self.op(0),
                // a size (`3 x 4 m`) has the word of the unit tables
                Op::Times if !sure && sp && self.lang == Lang::En && self.at(nums[k].1 + 1) != '×' => "",
                Op::Times if !sure && sp => Some(crate::units::lang(self.lang).map_or("", |u| u.times)).filter(|w| !w.is_empty()).unwrap_or(self.op(TIMES)),
                Op::Times if sure => self.op(TIMES),
                Op::Over => self.op(OVER),
                Op::Colon if equal || sp && bare && two => self.op(OVER),
                Op::Slash if equal && sp => self.op(OVER),
                _ => "",
            };
            let hu = self.lang == Lang::Hu && op == Op::Times && (sure || sp) && self.run(nums[k].0) == nums[k].1;
            if w.is_empty() && !hu {
                if !sure {
                    // a range or a score: what stands here is read elsewhere
                    if k == 0 {
                        return None;
                    }
                    break;
                }
                if out.is_empty() {
                    out = words(0, None);
                }
                out.push_str(&self.c[nums[k].1..nums[k + 1].0].iter().collect::<String>());
                out.push_str(&words(k + 1, None));
                done = nums[k + 1].1;
                continue;
            }
            changed = true;
            if out.is_empty() {
                out = words(0, None);
            }
            if hu {
                // háromszor négy
                out.truncate(out.rfind(|c: char| c == ' ').map_or(0, |x| x + 1));
                out.push_str(&crate::hu::times(val(k)));
                out.push(' ');
                out.push_str(&words(k + 1, None));
            } else {
                out.push_str(&format!("{0}{w}{0}", self.space()));
                out.push_str(&words(k + 1, Some(if op == Op::Colon || op == Op::Slash { Op::Over } else { op })));
            }
            done = nums[k + 1].1;
        }
        changed.then_some((out, done))
    }

    /// A number after an operator that asks for a case: jaettuna kahdella, děleno dvěma, osztva kettővel.
    fn after_op(&self, d: &str, times: bool, over: bool) -> String {
        let n: u128 = d.parse().unwrap_or(0);
        let pick = |t: &[&str]| t.get((n as usize).wrapping_sub(1)).filter(|_| n >= 1 && n <= 10).map(|s| s.to_string());
        let special = match self.lang {
            Lang::Fi if over => crate::fi::cardinal_case(n, crate::fi::Case::Ade).map(|w| w.concat()),
            Lang::Cs if over => pick(&["jednou", "dvěma", "třemi", "čtyřmi", "pěti", "šesti", "sedmi", "osmi", "devíti", "deseti"]),
            Lang::Sk if over => pick(&["jednou", "dvoma", "tromi", "štyrmi", "piatimi", "šiestimi", "siedmimi", "ôsmimi", "deviatimi", "desiatimi"]),
            Lang::Et if over => pick(&["ühega", "kahega", "kolmega", "neljaga", "viiega", "kuuega", "seitsmega", "kaheksaga", "üheksaga", "kümnega"]),
            Lang::Lt if over => pick(&["vieno", "dviejų", "trijų", "keturių", "penkių", "šešių", "septynių", "aštuonių", "devynių", "dešimties"]),
            Lang::Lv if over => pick(&["vienu", "diviem", "trim", "četriem", "pieciem", "sešiem", "septiņiem", "astoņiem", "deviņiem", "desmit"]),
            Lang::Hu if over => Some(crate::hu::with(n)),
            // სამი გამრავლებული ოთხზე
            Lang::Ka if times || over => {
                let w = self.number(d);
                Some(format!("{}ზე", w.strip_suffix('ი').unwrap_or(&w)))
            }
            _ => None,
        };
        special.unwrap_or_else(|| self.number(d))
    }

    /// The end of an address that starts at `i` and what it is: `name@host.tld`, `www.host.tld/path`, `https://...`,
    /// `host.com`.
    fn address(&self, i: usize) -> Option<(String, usize)> {
        let word = self.c[i..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        if !matches!(self.at(i + word), '.' | '-' | '_' | '@' | ':' | '+') {
            return None;
        }
        let part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | '/' | ':' | '%' | '+' | '~' | '?' | '=' | '&' | '#');
        let mut e = i;
        while e < self.c.len() && part(self.c[e]) {
            e += 1;
        }
        while e > i && matches!(self.c[e - 1], '.' | ':' | '?' | '-' | '&' | '#') {
            e -= 1;
        }
        let s: String = self.c[i..e].iter().collect();
        let (scheme, rest) = s.split_once("://").map_or(("", s.as_str()), |(a, b)| (a, b));
        let host = rest.split(['/', '?', '#', ':']).next()?;
        let mail = host.contains('@');
        let name = host.rsplit('@').next()?;
        let tld = name.rsplit('.').next()?;
        let labels = name.split('.').all(|l| !l.is_empty()) && name.contains('.');
        let web = !scheme.is_empty() || host.to_ascii_lowercase().starts_with("www.") || crate::TLD.contains(&tld.to_ascii_lowercase().as_str()) && name.bytes().any(|b| b.is_ascii_lowercase());
        // a lone file or product name (`setup.exe`, `Node.js`) is an address of two parts; `U.S.` and `3.pdf` are not
        if !labels || !tld.bytes().all(|b| b.is_ascii_alphabetic()) || tld.len() < 2 || !(mail || web) || mail && host.starts_with('@') || self.at(e).is_alphanumeric() {
            return None;
        }
        // the period after an abbreviation or a sentence that lost its space: `Ende.It`
        if !mail && scheme.is_empty() && !rest.contains('/') && !host.to_ascii_lowercase().starts_with("www.") && tld.starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        let mut out: Vec<String> = Vec::new();
        if !scheme.is_empty() {
            out.push(scheme.to_ascii_uppercase());
        }
        let dot = self.dot();
        if dot.is_empty() {
            return None;
        }
        let mut w = String::new();
        let mut in_host = true;
        let cs: Vec<char> = rest.chars().collect();
        let flush = |w: &mut String, out: &mut Vec<String>, tld: bool| {
            if w.is_empty() {
                return;
            }
            // two letters without a vowel, and the country codes that these languages name by their letters
            let vowel = w.bytes().any(|b| b"aeiouAEIOU".contains(&b));
            let named = tld && self.lang != Lang::Vi && (w.len() <= 4 && !vowel || w.len() == 2 && matches!(self.lang, Lang::De | Lang::Fr | Lang::Pt | Lang::Pl | Lang::Nl)) && !crate::spell::spell(&w.to_ascii_uppercase(), self.lang).unwrap_or_default().is_empty();
            out.push(if named { w.to_ascii_uppercase() } else { w.clone() });
            w.clear();
        };
        for (k, &x) in cs.iter().enumerate() {
            let sign = match x {
                '.' => Some(dot),
                '/' => Some(self.sign(SLASH)),
                '_' => Some(self.sign(UNDER)),
                '-' => Some(self.sign(DASH)),
                '@' if self.lang == Lang::Ru => Some("собака"),
                '@' if self.lang == Lang::Ja => Some("アットマーク"),
                '@' if self.lang.ar_dialect().is_some() => Some("آتْ"),
                '@' => Some("@"),
                c if c.is_ascii_alphanumeric() => None,
                _ => Some(""),
            };
            match sign {
                None => {
                    // digits and letters are read apart
                    if w.chars().last().is_some_and(|l| l.is_ascii_digit() != x.is_ascii_digit()) {
                        flush(&mut w, &mut out, false);
                    }
                    w.push(x);
                }
                Some(s) => {
                    flush(&mut w, &mut out, in_host && x == '/' || in_host && x == '.' && k + 4 >= cs.len());
                    in_host &= !matches!(x, '/' | '?' | '#');
                    // a slash at the end is not said
                    if !s.is_empty() && !(x == '/' && k + 1 == cs.len()) {
                        out.push(s.to_string());
                    }
                }
            }
        }
        flush(&mut w, &mut out, in_host);
        Some((out.join(" "), e))
    }
}

/// The digit a character stands for, in any script.
fn value(c: char) -> Option<char> {
    if c.is_ascii_digit() { Some(c) } else if c.is_ascii() { None } else { crate::native_digit(c) }
}

/// The text with these numbers and signs in words; `None` when there are none.
pub fn pass(text: &str, lang: Lang) -> Option<String> {
    let b = text.as_bytes();
    let digit = b.iter().any(|x| x.is_ascii_digit()) || !text.is_ascii() && text.chars().any(|c| !c.is_ascii() && crate::native_digit(c).is_some());
    let base = if lang.ar_dialect().is_some() { Lang::Ar } else if lang == Lang::ZhTw { lang } else { lang.base() };
    let p = Pass { c: &[], lang: if lang == Lang::ZhTw { lang } else { lang.base() }, say: TABLE.iter().find(|s| s.lang == base) };
    // (these read their own versions and addresses)
    let en = lang.base() == Lang::En || p.han();
    // a sign between two letters or digits, or before one: an address, a hashtag
    let web = !en && b.windows(2).any(|w| matches!(w[0], b'.' | b'@' | b'#' | b'/') && (w[1].is_ascii_alphanumeric() || w[0] == b'#' && w[1] >= 0x80 || w[0] == b'/' && w[1] == b'/'));
    if !digit && !web {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let p = Pass { c: &c, ..p };
    let mut out = String::with_capacity(text.len() + 32);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let x = c[i];
        let prev = p.back(i);
        let found = if value(x).is_some() || matches!(x, '+' | '(') && (p.dig(i + 1) || p.at(i + 1) == '(') {
            if !digit {
                None
            } else {
                let glued = matches!(prev, 'v' | 'V') && !p.back(i.max(1) - 1).is_alphanumeric();
                let joined = matches!(prev, '.' | ',' | '/' | ':' | '-' | '–' | '€' | '$' | '£' | '#' | '_' | '@') && i > 1 && (c[i - 2].is_alphanumeric() || matches!(prev, '€' | '$' | '£' | '#'));
                // (letters of a script without spaces may stand before a number)
                let letter = prev.is_alphanumeric() && !(crate::text::unspaced(prev) || (0xAC00..=0xD7A3).contains(&(prev as u32)));
                if !letter && !joined || glued {
                    let own_phone = matches!(p.lang, Lang::En | Lang::De);
                    let n = (!own_phone && !glued).then(|| p.phone(i)).flatten();
                    let n = n.or_else(|| (!en && value(x).is_some()).then(|| p.dotted(i)).flatten());
                    n.or_else(|| (value(x).is_some() && !glued).then(|| p.sum(i)).flatten())
                } else {
                    None
                }
            }
        } else if x == 'º' && value(prev).is_some() | (prev == ' ' && i > 1 && value(c[i - 2]).is_some()) && matches!(p.at(i + 1), 'C' | 'F') && !p.at(i + 2).is_alphanumeric() {
            // 100ºC typed with the ordinal sign
            Some(("°".to_string(), i + 1))
        } else if web && x.is_ascii_alphabetic() && !(prev.is_alphanumeric() || matches!(prev, '.' | '@' | '-' | '_' | '/')) {
            p.address(i)
        } else if web && x == '#' && !p.sign(HASH).is_empty() && p.at(i + 1).is_alphabetic() && !(prev.is_alphanumeric() || prev == '&' || prev == '#') {
            Some((format!("{} ", p.sign(HASH)), i + 1))
        } else {
            None
        };
        match found {
            Some((w, e)) => {
                let apart = !p.space().is_empty();
                if apart && out.ends_with(|c: char| c.is_alphanumeric()) {
                    out.push(' ');
                }
                out.push_str(&w);
                if apart && p.at(e).is_alphanumeric() && !w.ends_with(' ') {
                    out.push(' ');
                }
                (i, changed) = (e, true);
            }
            None if value(x).is_some() => {
                // the whole number, so that nothing starts inside it
                let e = p.run(i);
                out.extend(&c[i..e]);
                i = e;
            }
            None if web && x.is_ascii_alphabetic() => {
                while i < c.len() && c[i].is_ascii_alphabetic() {
                    out.push(c[i]);
                    i += 1;
                }
            }
            None => {
                out.push(x);
                i += 1;
            }
        }
    }
    changed.then_some(out)
}
