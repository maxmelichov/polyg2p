//! Numbers, dates, clock times, money, units and written abbreviations of Arabic text, as words.
//!
//! `expand` runs after `normalize` and before the tagger, on text whose digits are ASCII. Every word it writes
//! carries its vowels, so the tagger leaves it alone and the rules of the variety read it. It needs the
//! neighbours of a number, which the number reader of the shared pipeline does not see:
//!
//! - 3-10 before a counted noun take the form its gender asks for and the construct t (xamsat ʔajjaːm,
//!   xams sanawaːt; the dialects xams); 11-99 agree too (xams ʕaʃrat sana);
//! - a year after عام is oblique (ʔalfajn wa-ʔarbaʕa wa-ʕiʃriːn), after سنة also feminine;
//! - an hour, a day before a month and the number of a century or a rank are ordinals (as-saːʕa l-xaːmisa,
//!   al-qarn al-ħaːdiː wa-l-ʕiʃriːn).
//!
//! The dialects read cardinals in all of those places.

use super::{Dialect, Region};
use std::borrow::Cow;

/// How a number is said.
#[derive(Clone, Copy, Default)]
struct Form {
    /// the dialects' words, not MSA
    coll: bool,
    /// counts a feminine noun (θalaːθ sanawaːt, ʔiħdaː wa-ʕiʃruːn)
    fem: bool,
    /// -iːn / -ajn for -uːn / -aːn
    obl: bool,
    /// a counted noun or a scale word follows
    noun: bool,
    /// the dialect whose words are said (`coll`)
    d: Option<Dialect>,
}

impl Form {
    fn of(d: Dialect) -> Form {
        Form { coll: d.colloquial(), d: Some(d), ..Form::default() }
    }
    fn words(&self) -> &'static Count {
        self.d.map_or(&LEVANT, count)
    }
}

const ONES_M: [&str; 11] =
    ["صِفْر", "وَاحِد", "اِثْنَان", "ثَلَاثَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "ثَمَانِيَة", "تِسْعَة", "عَشَرَة"];
const ONES_F: [&str; 11] = ["صِفْر", "وَاحِدَة", "اِثْنَتَان", "ثَلَاث", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "ثَمَانِي", "تِسْع", "عَشْر"];
/// the first word of 13-19 before ʕaʃar / ʕaʃra
const TEEN_M: [&str; 7] = ["ثَلَاثَةَ", "أَرْبَعَةَ", "خَمْسَةَ", "سِتَّةَ", "سَبْعَةَ", "ثَمَانِيَةَ", "تِسْعَةَ"];
const TEEN_F: [&str; 7] = ["ثَلَاثَ", "أَرْبَعَ", "خَمْسَ", "سِتَّ", "سَبْعَ", "ثَمَانِيَ", "تِسْعَ"];
/// the stem of the tens 20-90, before -uːn / -iːn
const TENS: [&str; 8] = ["عِشْر", "ثَلَاث", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "ثَمَان", "تِسْع"];
const HUNDREDS: [&str; 7] = ["ثَلَاثُمِئَة", "أَرْبَعُمِئَة", "خَمْسُمِئَة", "سِتُّمِئَة", "سَبْعُمِئَة", "ثَمَانِمِئَة", "تِسْعُمِئَة"];

/// The number words of a dialect.
struct Count {
    ones: [&'static str; 11],
    /// "two" before a ten (Morocco žūž, but tnīn w-ʕəšrīn)
    two: &'static str,
    /// 3-10 before a noun (tlat, xams)
    short: [&'static str; 8],
    teens: [&'static str; 9],
    /// what 11-19 take before a noun: -ər, in Tunis -ən (ħdāšən alf)
    link: &'static str,
    tens: [&'static str; 8],
    /// 100, 200
    hundred: [&'static str; 2],
    /// 100 before a noun, when it is not `construct`
    hundred_noun: &'static str,
    hundreds: [&'static str; 7],
    /// the plural after 3-10: tlat talāf, Maghreb təlt ālāf
    thousands: &'static str,
}

const TENS_T: [&str; 8] = ["عِشْرِين", "تَلَاتِين", "أَرْبِعِين", "خَمْسِين", "سِتِّين", "سَبْعِين", "تَمَانِين", "تِسْعِين"];
const TENS_TH: [&str; 8] = ["عِشْرِين", "ثَلَاثِين", "أَرْبَعِين", "خَمْسِين", "سِتِّين", "سَبْعِين", "ثَمَانِين", "تِسْعِين"];
/// Cairo, the Hijaz: tultumiyya, rubʕumiyya
const HUNDREDS_U: [&str; 7] = ["تُلْتُمِيِّة", "رُبْعُمِيِّة", "خُمْسُمِيِّة", "سُتُّمِيِّة", "سُبْعُمِيِّة", "تُمْنُمِيِّة", "تُسْعُمِيِّة"];
const MIYYA: [&str; 2] = ["مِيِّة", "مِيتِيْن"];

/// The Levant (Wikibooks "Levantine Arabic/Numbers"; Lingualism, "Numbers in Palestinian Arabic"); also Libya, for which no
/// source was found.
static LEVANT: Count = Count {
    ones: ["صِفْر", "وَاحَد", "تْنَيْن", "تْلَاتِة", "أَرْبَعَة", "خَمْسِة", "سِتِّة", "سَبْعَة", "تْمَانْيِة", "تِسْعَة", "عَشَرَة"],
    two: "تْنَيْن",
    short: ["تْلَت", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "تْمَن", "تِسْع", "عَشْر"],
    teens: ["حْدَعْش", "طْنَعْش", "تْلَطَّعْش", "أَرْبَعْطَعْش", "خَمِسْطَعْش", "سِتَّعْش", "سَبَعْطَعْش", "تْمَنْطَعْش", "تِسِعْطَعْش"],
    link: "َر",
    tens: ["عِشْرِين", "تْلَاتِين", "أَرْبْعِين", "خَمْسِين", "سِتِّين", "سَبْعِين", "تْمَانِين", "تِسْعِين"],
    hundred: MIYYA,
    hundred_noun: "",
    hundreds: ["تْلَاتْمِيِّة", "أَرْبَعْمِيِّة", "خَمِسْمِيِّة", "سِتّْمِيِّة", "سَبَعْمِيِّة", "تْمَنْمِيِّة", "تِسِعْمِيِّة"],
    thousands: "تَلَاف",
};
/// Cairo and Upper Egypt (Lisaan Masry, "Numbers"; Lingualism, "Numbers in Egyptian Arabic").
static EGYPT: Count = Count {
    ones: ["صِفْر", "وَاحِد", "اِتْنَيْن", "تَلَاتَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "تَمَنْيَة", "تِسْعَة", "عَشَرَة"],
    two: "اِتْنَيْن",
    short: ["تَلَت", "أَرْبَع", "خَمَس", "سِتّ", "سَبَع", "تَمَن", "تِسَع", "عَشَر"],
    teens: ["حِدَاشَر", "اِتْنَاشَر", "تَلَتَّاشَر", "أَرْبَعْتَاشَر", "خَمَسْتَاشَر", "سِتَّاشَر", "سَبَعْتَاشَر", "تَمَنْتَاشَر", "تِسَعْتَاشَر"],
    link: "",
    tens: TENS_T,
    hundred: MIYYA,
    hundred_noun: "",
    hundreds: HUNDREDS_U,
    thousands: "تَلَاف",
};
/// Khartoum (Chan, "Numeral Systems of the World's Languages", Numeralbank copy, "Sudanese Arabic", for 1 to 40; the teens and the forms before a noun as
/// in Cairo; for the hundreds no source was found).
static SUDAN: Count = Count {
    ones: EGYPT.ones,
    two: EGYPT.two,
    short: EGYPT.short,
    teens: EGYPT.teens,
    link: "",
    tens: TENS_T,
    hundred: MIYYA,
    hundred_noun: "",
    hundreds: ["تَلَاتْمِيِّة", "أَرْبَعْمِيِّة", "خَمِسْمِيِّة", "سِتّْمِيِّة", "سَبَعْمِيِّة", "تَمَنْمِيِّة", "تِسِعْمِيِّة"],
    thousands: "تَلَاف",
};
/// Morocco (speakmoroccan.com, "Counting from 11 to 19": -r before a noun; Lingualism, "Numbers in Moroccan Arabic").
static MOROCCO: Count = Count {
    ones: ["صِفْر", "وَاحِد", "جُوج", "تْلَاتَة", "رَبْعَة", "خَمْسَة", "سَتَّة", "سَبْعَة", "تْمَنْيَة", "تْسْعُود", "عَشْرَة"],
    two: "تْنِين",
    short: ["تَلْت", "رَبْع", "خَمْس", "سَتّ", "سَبْع", "تْمَن", "تَسْع", "عَشْر"],
    teens: ["حْضَاش", "طْنَاش", "تْلَطَّاش", "رْبَعْطَاش", "خْمَسْطَاش", "سَطَّاش", "سْبَعْطَاش", "تْمَنْطَاش", "تْسَعْطَاش"],
    link: "َر",
    tens: ["عَشْرِين", "تْلَاتِين", "رَبْعِين", "خَمْسِين", "سَتِّين", "سَبْعِين", "تْمَانِين", "تَسْعِين"],
    hundred: ["مْيَة", "مِيتِين"],
    hundred_noun: "",
    hundreds: ["تَلْتْمْيَة", "رَبْعْمْيَة", "خَمْسْمْيَة", "سَتّْمْيَة", "سَبْعْمْيَة", "تْمَنْمْيَة", "تَسْعْمْيَة"],
    thousands: "آلَاف",
};
/// Algeria (Arabic Wikipedia, "لهجة جزائرية", for 1 to 20; the hundreds as in Morocco).
static ALGERIA: Count = Count {
    ones: ["صِفْر", "وَاحِد", "زُوج", "تْلَاتَة", "رَبْعَة", "خَمْسَة", "سَتَّة", "سَبْعَة", "تْمَنْيَة", "تَسْعَة", "عَشْرَة"],
    two: MOROCCO.two,
    short: MOROCCO.short,
    teens: ["حْدَاش", "طْنَاش", "تْلَطَّاش", "رْبَعْطَاش", "خْمَسْطَاش", "سَطَّاش", "سْبَعْطَاش", "تْمَنْطَاش", "تْسَعْطَاش"],
    link: "َر",
    tens: MOROCCO.tens,
    hundred: MOROCCO.hundred,
    hundred_noun: "",
    hundreds: MOROCCO.hundreds,
    thousands: "آلَاف",
};
/// Tunis (Lingualism, "Numbers in Tunisian Arabic"; French Wikipedia, "Arabe tunisien"): the first consonant of "three" is t.
static TUNIS: Count = Count {
    ones: ["صِفْر", "وَاحِد", "زُوز", "تْلَاثَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "ثْمَنْيَة", "تِسْعَة", "عَشْرَة"],
    two: "ثْنِين",
    short: ["تْلَاث", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "ثْمَن", "تِسْع", "عَشْر"],
    teens: ["حْدَاش", "ثْنَاش", "تْلُطَّاش", "أَرْبَعْطَاش", "خْمُسْطَاش", "سُطَّاش", "سْبَعْطَاش", "ثْمُنْطَاش", "تْسَعْطَاش"],
    link: "َن",
    tens: ["عِشْرِين", "تْلَاثِين", "أَرْبْعِين", "خَمْسِين", "سِتِّين", "سَبْعِين", "ثْمَانِين", "تِسْعِين"],
    hundred: ["مْيَة", "مِيتِين"],
    hundred_noun: "مْيَاتْ",
    hundreds: ["تْلَاثَمْيَة", "أَرْبْعَمْيَة", "خَمْسَمْيَة", "سِتَّمْيَة", "سَبْعَمْيَة", "ثْمَانِمْيَة", "تِسْعَمْيَة"],
    thousands: "آلَاف",
};
/// The Gulf, Najd, Bahrain, Oman, the Bedouin (Playaling, "Arabic numbers", column Gulf; dubaitravel.com, "الأرقام بالنطق الخليجي").
/// Iraq too: θ in 2, 3 and 8 is attested (kenoozarabia.ir), for its own 11 to 19 no source was found.
static GULF: Count = Count {
    ones: ["صِفْر", "وَاحِد", "اِثْنَيْن", "ثَلَاثَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "ثَمَانْيَة", "تِسْعَة", "عَشَرَة"],
    two: "اِثْنَيْن",
    short: ["ثَلَاث", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "ثَمَان", "تِسْع", "عَشْر"],
    teens: ["إِحْدَعَش", "اِثْنَعَش", "ثَلَتَّعَش", "أَرْبَعْتَعَش", "خَمْسْتَعَش", "سِتَّعَش", "سَبَعْتَعَش", "ثَمَنْتَعَش", "تِسَعْتَعَش"],
    link: "َر",
    tens: TENS_TH,
    hundred: MIYYA,
    hundred_noun: "",
    hundreds: ["ثَلَاثْمِيِّة", "أَرْبَعْمِيِّة", "خَمْسْمِيِّة", "سِتّْمِيِّة", "سَبْعْمِيِّة", "ثَمَانْمِيِّة", "تِسْعْمِيِّة"],
    thousands: "آلَاف",
};
/// The towns of the Hijaz (Wikipedia, "Hejazi Arabic", Numerals).
static HIJAZ: Count = Count {
    ones: EGYPT.ones,
    two: EGYPT.two,
    short: ["تَلَاتَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "تَمَنْيَة", "تِسْعَة", "عَشَرَة"],
    teens: ["إِحْدَعَش", "اِطْنَعَش", "تَلَطَّعَش", "أَرْبَعْطَعَش", "خَمِسْطَعَش", "سِطَّعَش", "سَبَعْطَعَش", "تَمَنْطَعَش", "تِسَعْطَعَش"],
    link: "َر",
    tens: TENS_T,
    hundred: MIYYA,
    hundred_noun: "",
    hundreds: HUNDREDS_U,
    thousands: "آلَاف",
};
/// Sanaa (Chan, "Yemen Arabic", Numeralbank copy); the hundreds as in the Gulf.
static YEMEN: Count = Count {
    ones: ["صِفْر", "وَاحِد", "اِثْنَيْن", "ثَلَاثَة", "أَرْبَعَة", "خَمْسَة", "سِتَّة", "سَبْعَة", "ثَمَانِيَة", "تِسْعَة", "عَشَرَة"],
    two: "اِثْنَيْن",
    short: ["ثَلَاث", "أَرْبَع", "خَمْس", "سِتّ", "سَبْع", "ثَمَان", "تِسْع", "عَشْر"],
    teens: ["حِدْعَاش", "اِثْنْعَاش", "ثَلَاثْعَاش", "أَرْبَعْتَاش", "خَمْسْتْعَاش", "سِتّْعَاش", "سَبْعْتَاش", "ثَمَانْطَاعْش", "تِسَعْتَاعْش"],
    link: "",
    tens: TENS_TH,
    hundred: ["مِيِّة", "مِيَتَيْن"],
    hundred_noun: "",
    hundreds: GULF.hundreds,
    thousands: "آلَاف",
};

/// A number word as `Count` writes it. Its marks are this file's, not a writer's: the sound rules of the dialect read it (Morocco tlaːta).
pub(crate) fn number_word(w: &str, d: Dialect) -> bool {
    let c = count(d);
    // (without the a before an alif, and the th of the formal language as t)
    let bare = |w: &str| w.trim_end_matches(['\u{064F}', '\u{064E}', '\u{0650}']).replace("\u{064E}ا", "ا").replace('ث', "ت");
    let w = bare(w);
    let listed = |w: &str| [&c.ones[..], &c.short, &c.teens, &c.tens, &c.hundred, &c.hundreds, &ONES_M, &[c.two, c.thousands]].iter().any(|l| l.iter().any(|x| bare(x) == w));
    listed(&w) || ["و", "وَ", "وْ", "وِ", "وُ"].iter().any(|p| w.strip_prefix(p).is_some_and(listed))
}

fn count(d: Dialect) -> &'static Count {
    match (d, d.region()) {
        (Dialect::Moroccan, _) => &MOROCCO,
        (Dialect::Algerian, _) => &ALGERIA,
        (Dialect::Tunisian, _) => &TUNIS,
        (Dialect::Hijazi, _) => &HIJAZ,
        (_, Region::Eg) => &EGYPT,
        (_, Region::Gulf | Region::Iq) => &GULF,
                (_, Region::Ye) => &YEMEN,
        (_, Region::Sd) => &SUDAN,
        _ => &LEVANT,
    }
}

/// The scale words: value, singular, plural (after 3-10); the dual is the singular + -aːn / -ajn (-eːn).
const SCALES: [(u128, &str, &str); 5] = [
    (1_000_000_000_000_000, "كْوَادْرِيلْيُون", "كْوَادْرِيلْيُونَات"),
    (1_000_000_000_000, "تِرِيلْيُون", "تِرِيلْيُونَات"),
    (1_000_000_000, "مِلْيَار", "مِلْيَارَات"),
    (1_000_000, "مِلْيُون", "مَلَايِين"),
    (1_000, "أَلْف", "آلَاف"),
];

/// The word with the t of tāʾ marbūṭa said (the construct state: xamsat, miʔat; the dialects miːt alf).
fn construct(w: &str) -> String {
    if let Some(s) = w.strip_suffix("مِيِّة") {
        return format!("{s}مِيتْ");
    }
    match w.strip_suffix('ة') {
        // (one vowel only: the source may write the fatha before the shadda, سِتَّة)
        Some(s) => {
            let k = s.trim_end_matches(super::is_mark).len();
            format!("{}{}َتْ", &s[..k], s[k..].replace(['\u{064E}', '\u{0650}'], ""))
        }
        None => w.to_string(),
    }
}

/// The number words whose tāʾ marbūṭa is said before the noun, in the spelling of a text (خَمْسَةْ كيلومترات, with a sukūn on the letter: `text`) or as
/// this module writes them for the reading (خَمْسَتْ). `None` when the text has none.
pub(crate) fn construct_as(t: &str, text: bool) -> Option<String> {
    let (from, to) = if text { ("َتْ", "َةْ") } else { ("َةْ", "َتْ") };
    if !t.contains(from) {
        return None;
    }
    let numeral = |w: &str| {
        let w = w.strip_prefix('و').map_or(w, |r| r.trim_start_matches('َ'));
        w == "عَشْر" || ONES_M[3..].iter().chain(&HUNDREDS).chain(&["مِئَة"]).any(|n| n.strip_suffix('ة').is_some_and(|n| n.trim_end_matches(['\u{064E}', '\u{0650}']) == w))
    };
    Some(t.split(' ').map(|w| match w.strip_suffix(from) {
        Some(stem) if numeral(stem) => format!("{stem}{to}"),
        _ => w.to_string(),
    }).collect::<Vec<_>>().join(" "))
}

fn dual(w: &str, f: Form) -> String {
    format!("{w}{}", if f.coll { "ِيْن" } else if f.obl { "َيْن" } else { "َان" })
}

/// 1-999 as groups that are joined with و.
fn hundreds(n: u128, f: Form, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, (n % 100) as usize);
    // the noun follows the last group
    if h > 0 {
        let w = match (h, f.coll) {
            (1, true) => f.words().hundred[0].to_string(),
            (1, false) => "مِئَة".to_string(),
            (2, true) => f.words().hundred[1].to_string(),
            (2, false) => format!("مِئَت{}", if f.obl { "َيْن" } else { "َان" }),
            (_, true) => f.words().hundreds[h - 3].to_string(),
            (_, false) => HUNDREDS[h - 3].to_string(),
        };
        out.push(match f.noun && r == 0 {
            true if f.coll && h == 1 && !f.words().hundred_noun.is_empty() => f.words().hundred_noun.into(),
            true => construct(&w),
            false => w,
        });
    }
    if r == 0 {
        return;
    }
    if f.coll {
        let c = f.words();
        match r {
            3..=10 if f.noun => out.push(c.short[r - 3].into()),
            1..=10 => out.push(c.ones[r].into()),
            // 11-19 before the noun: xamstˤaʕʃar joːm, Morocco ṭnāšər, Tunis ħdāšən
            11..=19 if f.noun && !c.link.is_empty() => {
                let w = c.teens[r - 11];
                out.push(format!("{}{}", w.strip_suffix("عَش").map_or(w.to_string(), |s| format!("{s}عْش")), c.link));
            }
            11..=19 => out.push(c.teens[r - 11].into()),
            _ => {
                match r % 10 {
                    0 => {}
                    2 => out.push(c.two.into()),
                    u => out.push(c.ones[u].into()),
                }
                out.push(c.tens[r / 10 - 2].into());
            }
        }
        return;
    }
    let two = |fem: bool| match (fem, f.obl) {
        (false, false) => "اِثْنَان",
        (false, true) => "اِثْنَيْن",
        (true, false) => "اِثْنَتَان",
        (true, true) => "اِثْنَتَيْن",
    };
    match r {
        2 => out.push(two(f.fem).into()),
        1..=10 if f.fem => out.push(ONES_F[r].into()),
        3..=10 if f.noun => out.push(construct(ONES_M[r])),
        1..=10 => out.push(ONES_M[r].into()),
        11..=19 => {
            let ten = match (f.fem, f.noun) {
                (false, _) => "عَشَر",
                (true, false) => "عَشْرَة",
                (true, true) => "عَشْرَتْ",
            };
            out.push(match (r, f.fem) {
                (11, false) => format!("أَحَدَ {ten}"),
                (11, true) => format!("إِحْدَى {ten}"),
                (12, false) => format!("{} {ten}", if f.obl { "اِثْنَيْ" } else { "اِثْنَا" }),
                (12, true) => format!("{} {ten}", if f.obl { "اِثْنَتَيْ" } else { "اِثْنَتَا" }),
                (_, false) => format!("{} {ten}", TEEN_M[r - 13]),
                (_, true) => format!("{} {ten}", TEEN_F[r - 13]),
            });
        }
        _ => {
            match (r % 10, f.fem) {
                (0, _) => {}
                (1, true) => out.push("إِحْدَى".into()),
                (2, x) => out.push(two(x).into()),
                (u, true) => out.push(if u == 8 { "ثَمَانٍ" } else { ONES_F[u] }.into()),
                (u, false) => out.push(ONES_M[u].into()),
            }
            out.push(format!("{}{}", TENS[r / 10 - 2], if f.obl { "ِين" } else { "ُون" }));
        }
    }
}

/// The words of a number (vowelled Arabic script); `None` past 10^18, where the digits are read one by one.
fn number(n: u128, f: Form) -> Option<String> {
    if n >= 1_000_000_000_000_000_000 {
        return None;
    }
    if n == 0 {
        return Some(ONES_M[0].into());
    }
    let mut out: Vec<String> = Vec::new();
    let mut n = n;
    for (v, one, many) in SCALES {
        let (m, last) = (n / v, n % v == 0);
        n %= v;
        // (the dialects say malyūn)
        let one = if f.coll && v == 1_000_000 { "مَلْيُون" } else { one };
        match m {
            0 => {}
            1 => out.push(one.into()),
            2 => out.push(dual(one, f)),
            _ => {
                let mut g = Vec::new();
                hundreds(m, Form { fem: false, noun: true, ..f }, &mut g);
                let plural = (3..=10).contains(&(m % 100));
                let scale = match (plural, f.coll) {
                    // tlat talaːf, xams talaːf
                    (true, true) if v == 1000 => f.words().thousands,
                    (true, _) => many,
                    _ => one,
                };
                out.push(format!("{} {scale}", and(&g, f)));
            }
        }
        if last {
            break;
        }
    }
    if n > 0 {
        hundreds(n, f, &mut out);
    }
    Some(and(&out, f))
}

/// The groups of a number joined with wa- (w- in the dialects).
fn and(g: &[String], f: Form) -> String {
    g.join(if f.coll { " و" } else { " وَ" })
}

/// Digits read one by one.
/// Is `w`, with its marks, a digit as `digits` writes it?
pub(super) fn is_digit_word(w: &str) -> bool {
    ONES_M.contains(&w)
        || [&LEVANT, &EGYPT, &MOROCCO, &ALGERIA, &TUNIS, &GULF, &YEMEN].iter().any(|c| c.ones.contains(&w))
}

fn digits(s: &str, d: Dialect) -> String {
    let t = if d.colloquial() { &count(d).ones } else { &ONES_M };
    s.bytes().filter(u8::is_ascii_digit).map(|b| t[(b - b'0') as usize]).collect::<Vec<_>>().join(" ")
}

/// An MSA ordinal with the article, 1-100, in the form after a preposition or in apposition (al-ʕiʃriːn).
fn ordinal(n: usize, fem: bool) -> Option<String> {
    const M: [&str; 10] = ["أَوَّل", "ثَّانِي", "ثَّالِث", "رَّابِع", "خَامِس", "سَّادِس", "سَّابِع", "ثَّامِن", "تَّاسِع", "عَاشِر"];
    const F: [&str; 10] = ["أُولَى", "ثَّانِيَة", "ثَّالِثَة", "رَّابِعَة", "خَامِسَة", "سَّادِسَة", "سَّابِعَة", "ثَّامِنَة", "تَّاسِعَة", "عَاشِرَة"];
    let unit = |u: usize| match (u, fem) {
        (1, false) => "حَادِي",
        (1, true) => "حَادِيَة",
        (u, false) => M[u - 1],
        (u, true) => F[u - 1],
    };
    Some(match n {
        1..=10 => format!("ال{}", if fem { F[n - 1] } else { M[n - 1] }),
        11..=19 => format!("ال{} {}", unit(n - 10), if fem { "عَشْرَة" } else { "عَشَر" }),
        20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 => format!("ال{}ِين", TENS[n / 10 - 2]),
        21..=99 => format!("ال{} وَال{}ِين", unit(n % 10), TENS[n / 10 - 2]),
        100 => "المِئَة".into(),
        _ => return None,
    })
}

/// The months: the names of Egypt and the Gulf (also MSA), of the Levant and Iraq, of Algeria and Tunisia, of
/// Morocco, and the Hijri months.
const MONTHS: [&str; 12] = [
    "يَنَايِر", "فِبْرَايِر", "مَارِس", "أَبْرِيل", "مَايُو", "يُونْيُو", "يُولْيُو", "أُغُسْطُس", "سِبْتَمْبِر", "أُكْتُوبَر", "نُوفَمْبِر", "دِيسَمْبِر",
];
const MONTHS_LEV: [&str; 12] = [
    "كَانُون التَّانِي", "شْبَاط", "آذَار", "نِيسَان", "أَيَّار", "حْزَيْرَان", "تَمُّوز", "آب", "أَيْلُول", "تِشْرِين الأَوَّل", "تِشْرِين التَّانِي", "كَانُون الأَوَّل",
];
const MONTHS_DZ: [&str; 12] =
    ["جَانْفِي", "فِيفْرِي", "مَارِس", "أَفْرِيل", "مَاي", "جْوَان", "جْوِيلْيَة", "أُوت", "سِبْتَمْبِر", "أُكْتُوبِر", "نُوفَمْبِر", "دِيسَمْبِر"];
const MONTHS_MA: [&str; 12] =
    ["يَنَايِر", "فِبْرَايِر", "مَارْس", "أَبْرِيل", "مَاي", "يُونْيُو", "يُولْيُوز", "غُشْت", "شُتَنْبِر", "أُكْتُوبَر", "نُوَنْبِر", "دُجَنْبِر"];
const MONTHS_HIJRI: [&str; 12] = [
    "مُحَرَّم", "صَفَر", "رَبِيع الأَوَّل", "رَبِيع الآخِر", "جُمَادَى الأُولَى", "جُمَادَى الآخِرَة", "رَجَب", "شَعْبَان", "رَمَضَان", "شَوَّال",
    "ذِي القَعْدَة", "ذِي الحِجَّة",
];
/// Written month names (first word) after which a day is an ordinal and a four-digit number a year.
const MONTH_WORDS: &[&str] = &[
    "يناير", "فبراير", "مارس", "أبريل", "ابريل", "إبريل", "مايو", "يونيو", "يونيه", "يوليو", "يوليه", "أغسطس", "اغسطس", "سبتمبر", "أكتوبر", "اكتوبر",
    "نوفمبر", "ديسمبر", "كانون", "شباط", "آذار", "اذار", "نيسان", "أيار", "ايار", "حزيران", "تموز", "آب", "أيلول", "ايلول", "تشرين", "جانفي", "فيفري",
    "أفريل", "ماي", "جوان", "جويلية", "أوت", "يوليوز", "غشت", "شتنبر", "نونبر", "دجنبر", "محرم", "صفر", "ربيع", "جمادى", "رجب", "شعبان", "رمضان", "شوال",
];

/// A currency: singular, plural (3-10), feminine, the adjective after it (masculine, feminine), its hundredth.
struct Money {
    one: &'static str,
    many: &'static str,
    fem: bool,
    adj: Option<(&'static str, &'static str)>,
    cent: Option<(&'static str, &'static str)>,
}
const fn money(one: &'static str, many: &'static str, fem: bool, adj: Option<(&'static str, &'static str)>, cent: Option<(&'static str, &'static str)>) -> Money {
    Money { one, many, fem, adj, cent }
}
const CENT: Option<(&str, &str)> = Some(("سِنْت", "سِنْتَات"));
const FILS: Option<(&str, &str)> = Some(("فِلْس", "فُلُوس"));
const QIRSH: Option<(&str, &str)> = Some(("قِرْش", "قُرُوش"));
const HALALA: Option<(&str, &str)> = Some(("هَلَلَة", "هَلَلَات"));
const CENTIME: Option<(&str, &str)> = Some(("سَنْتِيم", "سَنْتِيمَات"));

const RIYAL: (&str, &str) = ("رِيَال", "رِيَالَات");
const DINAR: (&str, &str) = ("دِينَار", "دَنَانِير");
const DIRHAM: (&str, &str) = ("دِرْهَم", "دَرَاهِم");
const POUND: (&str, &str) = ("جُنَيْه", "جُنَيْهَات");
const LIRA: (&str, &str) = ("لِيرَة", "لِيرَات");
const DOLLAR: (&str, &str) = ("دُولَار", "دُولَارَات");

/// Signs, ISO codes and written abbreviations of currencies, the longer spellings first.
const CURRENCY: &[(&str, Money)] = &[
    ("US$", money(DOLLAR.0, DOLLAR.1, false, None, CENT)),
    ("$", money(DOLLAR.0, DOLLAR.1, false, None, CENT)),
    ("USD", money(DOLLAR.0, DOLLAR.1, false, None, CENT)),
    ("€", money("يُورُو", "يُورُو", false, None, CENT)),
    ("EUR", money("يُورُو", "يُورُو", false, None, CENT)),
    ("£", money(POUND.0, POUND.1, false, Some(("إِسْتَرْلِينِي", "إِسْتَرْلِينِيَّة")), Some(("بِنْس", "بِنْسَات")))),
    ("GBP", money(POUND.0, POUND.1, false, Some(("إِسْتَرْلِينِي", "إِسْتَرْلِينِيَّة")), Some(("بِنْس", "بِنْسَات")))),
    ("¥", money("يِنّ", "يِنَّات", false, None, None)),
    ("₪", money("شِيكِل", "شَوَاكِل", false, None, None)),
    ("₺", money(LIRA.0, LIRA.1, true, Some(("تُرْكِيَّة", "تُرْكِيَّة")), None)),
    ("₹", money("رُوبِيَة", "رُوبِيَات", true, None, None)),
    ("₽", money("رُوبْل", "رُوبْلَات", false, None, None)),
    ("ر.س", money(RIYAL.0, RIYAL.1, false, Some(("سَعُودِي", "سَعُودِيَّة")), HALALA)),
    ("SAR", money(RIYAL.0, RIYAL.1, false, Some(("سَعُودِي", "سَعُودِيَّة")), HALALA)),
    ("ر.ق", money(RIYAL.0, RIYAL.1, false, Some(("قَطَرِي", "قَطَرِيَّة")), None)),
    ("ر.ع", money(RIYAL.0, RIYAL.1, false, Some(("عُمَانِي", "عُمَانِيَّة")), None)),
    ("ر.ي", money(RIYAL.0, RIYAL.1, false, Some(("يَمَنِي", "يَمَنِيَّة")), None)),
    ("د.إ", money(DIRHAM.0, DIRHAM.1, false, Some(("إِمَارَاتِي", "إِمَارَاتِيَّة")), FILS)),
    ("AED", money(DIRHAM.0, DIRHAM.1, false, Some(("إِمَارَاتِي", "إِمَارَاتِيَّة")), FILS)),
    ("د.م", money(DIRHAM.0, DIRHAM.1, false, Some(("مَغْرِبِي", "مَغْرِبِيَّة")), CENTIME)),
    ("MAD", money(DIRHAM.0, DIRHAM.1, false, Some(("مَغْرِبِي", "مَغْرِبِيَّة")), CENTIME)),
    ("د.ك", money(DINAR.0, DINAR.1, false, Some(("كُوَيْتِي", "كُوَيْتِيَّة")), None)),
    ("KWD", money(DINAR.0, DINAR.1, false, Some(("كُوَيْتِي", "كُوَيْتِيَّة")), None)),
    ("د.أ", money(DINAR.0, DINAR.1, false, Some(("أُرْدُنِّي", "أُرْدُنِّيَّة")), None)),
    ("JOD", money(DINAR.0, DINAR.1, false, Some(("أُرْدُنِّي", "أُرْدُنِّيَّة")), None)),
    ("د.ب", money(DINAR.0, DINAR.1, false, Some(("بَحْرَيْنِي", "بَحْرَيْنِيَّة")), None)),
    ("د.ع", money(DINAR.0, DINAR.1, false, Some(("عِرَاقِي", "عِرَاقِيَّة")), None)),
    ("د.ت", money(DINAR.0, DINAR.1, false, Some(("تُونِسِي", "تُونِسِيَّة")), None)),
    ("د.ج", money(DINAR.0, DINAR.1, false, Some(("جَزَائِرِي", "جَزَائِرِيَّة")), CENTIME)),
    ("د.ل", money(DINAR.0, DINAR.1, false, Some(("لِيبِي", "لِيبِيَّة")), None)),
    ("ج.م", money(POUND.0, POUND.1, false, Some(("مِصْرِي", "مِصْرِيَّة")), QIRSH)),
    ("EGP", money(POUND.0, POUND.1, false, Some(("مِصْرِي", "مِصْرِيَّة")), QIRSH)),
    ("ج.س", money(POUND.0, POUND.1, false, Some(("سُودَانِي", "سُودَانِيَّة")), None)),
    ("ل.ل", money(LIRA.0, LIRA.1, true, Some(("لُبْنَانِيَّة", "لُبْنَانِيَّة")), None)),
    ("ل.س", money(LIRA.0, LIRA.1, true, Some(("سُورِيَّة", "سُورِيَّة")), None)),
];

/// Units written after a number: abbreviation, singular, plural (3-10), feminine, what follows it.
const UNITS: &[(&str, &str, &str, bool, &str)] = &[
    ("كم/س", "كِيلُومِتْر", "كِيلُومِتْرَات", false, " فِي السَّاعَة"),
    ("كم/ساعة", "كِيلُومِتْر", "كِيلُومِتْرَات", false, " فِي السَّاعَة"),
    ("كم²", "كِيلُومِتْر", "كِيلُومِتْرَات", false, " مُرَبَّع"),
    ("كم2", "كِيلُومِتْر", "كِيلُومِتْرَات", false, " مُرَبَّع"),
    ("كم", "كِيلُومِتْر", "كِيلُومِتْرَات", false, ""),
    ("سم", "سَنْتِيمِتْر", "سَنْتِيمِتْرَات", false, ""),
    ("ملم", "مِلِّيمِتْر", "مِلِّيمِتْرَات", false, ""),
    ("مم", "مِلِّيمِتْر", "مِلِّيمِتْرَات", false, ""),
    ("مل", "مِلِّيلِتْر", "مِلِّيلِتْرَات", false, ""),
    ("ملغ", "مِلِّيغْرَام", "مِلِّيغْرَامَات", false, ""),
    ("كجم", "كِيلُوغْرَام", "كِيلُوغْرَامَات", false, ""),
    ("كغم", "كِيلُوغْرَام", "كِيلُوغْرَامَات", false, ""),
    ("كلغ", "كِيلُوغْرَام", "كِيلُوغْرَامَات", false, ""),
    ("كلم", "كِيلُومِتْر", "كِيلُومِتْرَات", false, ""),
    ("كغ", "كِيلُوغْرَام", "كِيلُوغْرَامَات", false, ""),
    ("كج", "كِيلُوغْرَام", "كِيلُوغْرَامَات", false, ""),
    ("غم", "غْرَام", "غْرَامَات", false, ""),
    ("جم", "غْرَام", "غْرَامَات", false, ""),
    ("غ", "غْرَام", "غْرَامَات", false, ""),
    ("م²", "مِتْر", "أَمْتَار", false, " مُرَبَّع"),
    ("م2", "مِتْر", "أَمْتَار", false, " مُرَبَّع"),
    ("م³", "مِتْر", "أَمْتَار", false, " مُكَعَّب"),
    ("م3", "مِتْر", "أَمْتَار", false, " مُكَعَّب"),
    ("م", "مِتْر", "أَمْتَار", false, ""),
    ("°م", "دَرَجَة", "دَرَجَات", true, " مِئَوِيَّة"),
    ("° م", "دَرَجَة", "دَرَجَات", true, " مِئَوِيَّة"),
    ("°C", "دَرَجَة", "دَرَجَات", true, " مِئَوِيَّة"),
    ("°", "دَرَجَة", "دَرَجَات", true, ""),
    // Latin symbols (the names: Unicode CLDR, units)
    ("min", "دَقِيقَة", "دَقَائِق", true, ""),
    ("h", "سَاعَة", "سَاعَات", true, ""),
    ("s", "ثَانِيَة", "ثَوَانٍ", true, ""),
    ("ms", "مِلِّي ثَانِيَة", "مِلِّي ثَانِيَة", true, ""),
    ("t", "طُنّ", "أَطْنَان", false, ""),
    ("ha", "هِكْتَار", "هِكْتَارَات", false, ""),
    ("dl", "دِيسِيلِتْر", "دِيسِيلِتْرَات", false, ""),
    ("µg", "مِيكْرُوغْرَام", "مِيكْرُوغْرَامَات", false, ""),
    ("kWh", "كِيلُووَاط", "كِيلُووَاط", false, " سَاعَة"),
    ("kW", "كِيلُووَاط", "كِيلُووَاط", false, ""),
    ("MW", "مِيغَاوَاط", "مِيغَاوَاط", false, ""),
    ("W", "وَاط", "وَاط", false, ""),
    ("V", "فُولْت", "فُولْت", false, ""),
    ("Hz", "هِرْتز", "هِرْتز", false, ""),
    ("kHz", "كِيلُوهِرْتز", "كِيلُوهِرْتز", false, ""),
    ("MHz", "مِيغَاهِرْتز", "مِيغَاهِرْتز", false, ""),
    ("GHz", "غِيغَاهِرْتز", "غِيغَاهِرْتز", false, ""),
    ("kbit", "كِيلُوبِت", "كِيلُوبِت", false, ""),
    ("Mbit", "مِيغَابِت", "مِيغَابِت", false, ""),
    ("Gbit", "غِيغَابِت", "غِيغَابِت", false, ""),
    ("kB", "كِيلُوبَايْت", "كِيلُوبَايْت", false, ""),
    ("TB", "تِيرَابَايْت", "تِيرَابَايْت", false, ""),
    ("kcal", "كِيلُو سُعْرَة", "كِيلُو سُعْرَة", true, ""),
    ("kJ", "كِيلُو جُول", "كِيلُو جُول", false, ""),
    ("bar", "بَار", "بَار", false, ""),
    ("mbar", "مِلِّي بَار", "مِلِّي بَار", false, ""),
    ("hPa", "هِكْتُوبَاسْكَال", "هِكْتُوبَاسْكَال", false, ""),
    ("dB", "دِيسِيبِل", "دِيسِيبِل", false, ""),
];

/// Counted plurals (after 3-10) by the gender of their singular, from the words that follow a number in UN
/// records, Global Voices and the Common Voice sentences. A plural in -āt that is not listed is feminine.
const COUNT_F: &[&str] = &[
    "دقائق", "دقايق", "وظائف", "نساء", "دول", "طائرات", "مناطق", "نقاط", "قذائف", "سنين", "فئات", "لغات", "قضايا", "مدارس", "مدن", "مركبات", "لجان",
    "مراحل", "ليال", "ليالي", "ليالٍ", "ثوان", "ثواني", "ثوانٍ", "رسائل", "قنابل", "قارات", "كتائب", "حوادث", "نجوم", "قرى", "قواعد", "غرف", "تهم", "جرائم", "أسر",
    "قطع", "مسائل", "مواد", "وفيات", "فرق", "جزر", "صور", "منح", "صحف", "بنات", "أخوات", "اخوات", "سور", "آيات", "قصص", "طرق", "كتل", "شقق", "سفن", "أغان", "أغاني", "جولات", "لوحات",
    "عائلات", "عوائل", "مهمات", "جوائز", "محاكم", "بنايات", "نسخ", "دفعات", "كؤوس", "ركلات", "ميداليات", "أمهات", "جهات", "حقائب", "حدائق", "خطط", "أسهم",
];
const COUNT_M: &[&str] = &[
    "ملايين", "بلايين", "مليارات", "تريليونات", "آلاف", "الاف", "أيام", "ايام", "أشهر", "اشهر", "شهور", "أشخاص", "اشخاص", "أعوام", "اعوام", "بلدان", "أسابيع", "اسابيع", "أعضاء", "اعضاء", "أطفال",
    "اطفال", "كيلومترات", "كيلوغرامات", "سنتيمترات", "مليمترات", "لترات", "موظفين", "مواقع", "أفراد", "افراد", "عقود", "رجال", "مراكز", "أرباع", "مشاريع", "أضعاف", "مقاعد", "اجتماعات", "دولارات", "ريالات", "جنيهات", "دنانير",
    "دراهم", "أمتار", "امتار", "قضاة", "جنود", "أجزاء", "مكاتب", "متهمين", "برامج", "عناصر", "أطنان", "مواطنين", "أمثال", "أشياء", "أميال", "أقسام", "خبراء", "تقارير", "ضباط",
    "أنواع", "انواع", "مرشحين", "مدنيين", "صحفيين", "صحافيين", "أحكام", "أهداف", "اهداف", "طوابق", "مستويات", "منازل", "قتلى", "جرحى", "طلبات", "كتب", "أماكن", "أرقام", "قطاعات", "مجالات", "ممثلين",
    "طلاب", "سجناء", "فروع", "أقاليم", "نواب", "وزراء", "نشطاء", "ناشطين", "أطراف", "فصول", "أجهزة", "صواريخ", "مساعدين", "شبان", "شباب", "قرون", "مستشفيات", "أطباء", "كلاب", "أصوات", "قرارات", "أخماس",
    "مستخدمين", "عروض", "أفلام", "أولاد", "اولاد", "مؤتمرات", "نظم", "أسئلة", "مسلحين", "أجيال", "أقدام", "أحزاب", "خيارات", "مواضيع", "مبادئ", "مرافق", "مجلدات", "كيانات", "لاعبين", "ملاعب", "كتاب",
    "دروس", "بيوت", "أبواب", "إخوة", "أخوة", "اخوة", "أبناء", "أشقاء", "أصدقاء", "ركاب", "عمال", "معلمين", "مهندسين", "أسباب", "أمور", "أركان", "أفكار", "خطوط", "ألوان", "أحرف", "حروف", "أسطر", "أسماء",
    "مقالات", "أوراق", "أكواب", "أطباق", "صناديق", "محلات", "فنادق", "مطاعم", "متاجر", "مطارات", "انفجارات", "إصدارات", "مهرجانات", "اتفاقات", "احتمالات", "متر", "أمراض", "أحياء", "شوارع", "سجون",
];
const SCALE: &[&str] = &["مليون", "مليونا", "ألف", "ألفا", "مليار", "مليارا"];
/// Counted nouns in the singular, as after 11-100 (masculine).
const COUNT_ONE: &[&str] = &[
    "يوما", "عاما", "شهرا", "شخصا", "دولارا", "فردا", "طنا", "كيلومترا", "مترا", "طفلا", "دينارا", "ريالا", "جنيها", "درهما", "موظفا", "لاعبا", "طالبا", "كتابا", "مقعدا", "عضوا", "بلدا", "يوم", "شهر", "عام",
    "شخص", "دولار", "طن", "كيلومتر", "متر", "طفل", "دينار", "ريال", "جنيه", "درهم", "كيلو", "يورو", "جندي", "لاجئ", "فرد", "طالب", "كيلومترات",
];

/// Is `w`, without marks, a masculine noun as it stands after a numeral of 3 to 10: one of the list, or a plural by its shape
/// (fuʕuːl, ʔafʕaːl, ʔafʕila, fuʕalaːʔ, mafaːʕil and mafaːʕiːl, -iːn)? The shapes are those of nouns only: a perfect like ʔaʕlana has no
/// ā before its last letter.
pub(super) fn counted_plural(w: &str) -> bool {
    let c: Vec<char> = crate::chars::vec(&w);
    let n = c.len();
    if COUNT_M.contains(&w) {
        return true;
    }
    let prefixed = c.first().is_some_and(|c| matches!(c, 'ب' | 'ل' | 'ف' | 'و' | 'ت' | 'ي' | 'ا' | 'س'));
    if n < 4 || COUNT_F.contains(&w) || w == "أثناء" || w.starts_with("ال") {
        return false;
    }
    n == 4 && !prefixed && c[2] == 'و' && c[1] != 'ا'
        || n == 5 && c[0] == 'أ' && (c[3] == 'ا' || c[4] == 'ة')
        || n > 4 && !prefixed && (w.ends_with("اء") || w.ends_with("ين") || c[2] == 'ا' && (n == 5 && !matches!(c[4], 'ة' | 'ه' | 'ت' | 'ا') || n == 6 && c[4] == 'ي'))
}

/// Is `w`, without marks, a noun in the singular as it stands after 100?
pub(super) fn counted_singular(w: &str) -> bool {
    COUNT_ONE.contains(&w) || SCALE.contains(&w) || matches!(w, "سنة" | "مرة" | "دولة" | "صفحة" | "ساعة" | "دقيقة" | "ليرة" | "كلمة" | "امرأة" | "درجة")
}
/// Words before a number that name what it numbers (an article, a page, a figure): no counted noun follows it.
const NUMBERED: &[&str] = &["المادة", "للمادة", "بالمادة", "والمادة", "الفقرة", "للفقرة", "بالفقرة", "البند", "الفصل", "الباب", "القسم", "الجدول", "الصفحة", "صفحة", "رقم", "الرقم", "الساعة", "المرفق"];
/// Nouns whose number is an ordinal (al-qarn al-ħaːdiː wa-l-ʕiʃriːn), besides every noun before الـ + a number.
const ORDINAL_M: &[&str] = &["القرن", "المركز", "الطابق"];
const ORDINAL_F: &[&str] = &["الذكرى", "المرتبة"];

const DOTTED: &[(&str, &str)] = &[
    ("ج.م.ع", "جُمْهُورِيَّة مِصْر العَرَبِيَّة"), ("أ.د", "أُسْتَاذ دُكْتُور"), ("ا.د", "أُسْتَاذ دُكْتُور"), ("ق.م", "قَبْل المِيلَاد"), ("ص.ب", "صُنْدُوق بَرِيد"),
];

fn is_ar(c: char) -> bool {
    ('\u{0621}'..='\u{064A}').contains(&c) || super::is_mark(c)
}

/// Any sign `expand` reads?
fn wanted(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit() || matches!(c, '$' | '€' | '£' | '¥' | '₪' | '₺' | '₹' | '₽' | '&' | '=' | '+' | '×' | '÷' | '%' | '½' | '¼' | '¾' | '⅓' | '⅔'))
        || text.contains("د.") || text.contains("م.") || text.contains("د/") || text.contains("ص.") || text.contains("ق.") || text.contains("لخ")
}

struct Num {
    /// the integer part, and its digits as written (without separators)
    int: u128,
    raw: String,
    frac: Option<String>,
    /// written with thousands separators
    sep: bool,
    end: usize,
}

struct Reader<'a> {
    c: &'a [char],
    d: Dialect,
    out: String,
    /// the number after a preposition or in a construct: -iːn, -ajn
    obl: bool,
}

impl Reader<'_> {
    fn at(&self, i: usize) -> Option<char> {
        self.c.get(i).copied()
    }
    fn digit(&self, i: usize) -> bool {
        self.at(i).is_some_and(|c| c.is_ascii_digit())
    }
    fn run(&self, i: usize) -> usize {
        self.c[i.min(self.c.len())..].iter().take_while(|c| c.is_ascii_digit()).count()
    }
    fn coll(&self) -> bool {
        self.d.colloquial()
    }
    fn form(&self) -> Form {
        Form { obl: self.obl, ..Form::of(self.d) }
    }

    /// Notes whether the word before the number governs it (min, ʔilaː, fiː, bi-, nisbat ...).
    fn case(&mut self) {
        const GOVERN: &[&str] = &[
            "من", "إلى", "الى", "في", "على", "عن", "منذ", "بعد", "قبل", "خلال", "بين", "حتى", "نحو", "حوالي", "قرابة", "بنحو", "بحوالي", "نسبة", "بنسبة", "مدة",
            "لمدة", "قيمة", "بقيمة", "مبلغ", "بمبلغ", "مسافة", "سن", "بعمر", "عمر", "دون", "فوق", "تحت", "مقابل", "كل", "بمقدار", "بمعدل", "بعدد", "ب", "ل", "ك", "وب", "ول", "فب",
        ];
        let w = self.before().0;
        self.obl = !self.coll() && (GOVERN.contains(&w.as_str()) || w.strip_prefix('و').is_some_and(|x| GOVERN.contains(&x)));
    }

    /// A number at `i`: 1234, 1,234,567, 1.234.567, 3.5, 1,234.5
    fn num(&self, i: usize) -> Num {
        let n = self.run(i);
        let mut raw: String = self.c[i..i + n].iter().collect();
        let mut e = i + n;
        let mut sep = false;
        if (1..=3).contains(&n) && raw != "0" {
            for s in [',', '.'] {
                let mut k = e;
                let mut groups = 0;
                while self.at(k) == Some(s) && self.run(k + 1) == 3 {
                    k += 4;
                    groups += 1;
                }
                // one group after a full stop is a decimal (1.234), after a comma a thousand (1,234)
                if groups >= if s == ',' { 1 } else { 2 } {
                    raw.extend(self.c[e..k].iter().filter(|c| c.is_ascii_digit()));
                    e = k;
                    sep = true;
                    break;
                }
            }
        }
        let mut frac = None;
        if self.at(e) == Some('.') && self.digit(e + 1) || !sep && self.at(e) == Some(',') && matches!(self.run(e + 1), 1 | 2) {
            let k = self.run(e + 1);
            // (not a dotted list or an address: 1.2.3)
            if !(self.at(e + 1 + k) == Some('.') && self.digit(e + 2 + k)) {
                frac = Some(self.c[e + 1..e + 1 + k].iter().collect());
                e += 1 + k;
            }
        }
        Num { int: raw.parse().unwrap_or(u128::MAX), raw, frac, sep, end: e }
    }

    fn word(&mut self, w: &str) {
        if self.out.ends_with(|c: char| !c.is_whitespace() && !matches!(c, '(' | '[' | '"' | '«' | '“')) {
            self.out.push(' ');
        }
        self.out.push_str(w);
    }

    /// The word written before the number (its letters), and whether a proclitic or the article is attached to it.
    fn before(&self) -> (String, bool) {
        let t = self.out.trim_end_matches(' ');
        let attached = t.len() == self.out.len();
        let w: String = t.chars().rev().take_while(|&c| is_ar(c)).filter(|&c| !super::is_mark(c)).collect();
        (w.chars().rev().collect(), attached && !w.is_empty())
    }

    /// The word after position `i` (a space between), and where it ends.
    fn after(&self, i: usize) -> (String, usize) {
        let mut k = i;
        while self.at(k) == Some(' ') {
            k += 1;
        }
        let s = k;
        while self.at(k).is_some_and(is_ar) {
            k += 1;
        }
        (self.c[s..k].iter().filter(|&&c| !super::is_mark(c)).collect(), k)
    }

    /// Does the spelling `s` stand at `i`, not inside a longer word?
    fn spelled(&self, i: usize, s: &str) -> Option<usize> {
        let n = s.chars().count();
        if self.c.len() < i + n || !self.c[i..i + n].iter().copied().eq(s.chars()) {
            return None;
        }
        let e = i + n;
        let last = s.chars().next_back()?;
        (!last.is_alphanumeric() || !self.at(e).is_some_and(|c| c.is_alphanumeric())).then_some(e)
    }

    fn plain(&self, n: &Num, f: Form) -> String {
        let int = if n.raw.len() > 2 && n.raw.starts_with('0') { digits(&n.raw, self.d) } else { number(n.int, f).unwrap_or_else(|| digits(&n.raw, self.d)) };
        match &n.frac {
            None => int,
            Some(x) => {
                let frac = if x.len() <= 2 && !x.starts_with('0') { number(x.parse().unwrap_or(0), f) } else { None };
                format!("{int} {} {}", super::DECIMAL, frac.unwrap_or_else(|| digits(x, self.d)))
            }
        }
    }

    /// A year: oblique, feminine after سنة.
    fn year(&self, y: u128, fem: bool) -> String {
        number(y, Form { obl: true, fem, ..self.form() }).unwrap_or_default()
    }

    fn month(&self, m: usize, hijri: bool) -> &'static str {
        let t = match (hijri, self.d.region(), self.d) {
            (true, ..) => &MONTHS_HIJRI,
            (_, Region::Lev | Region::Iq, _) => &MONTHS_LEV,
            (_, _, Dialect::Algerian | Dialect::Tunisian) => &MONTHS_DZ,
            (_, _, Dialect::Moroccan) => &MONTHS_MA,
            _ => &MONTHS,
        };
        t[m - 1]
    }

    fn day(&self, d: usize) -> String {
        if self.coll() { number(d as u128, self.form()).unwrap_or_default() } else { ordinal(d, false).unwrap_or_default() }
    }

    /// 12/5/2024, 12-05-2024, 2024-05-12, 12.5.2024: day before month unless the numbers rule it out.
    fn date(&self, i: usize) -> Option<(String, usize)> {
        let a = self.run(i);
        let s = self.at(i + a).filter(|c| matches!(c, '/' | '-' | '.'))?;
        let j = i + a + 1;
        let b = self.run(j);
        if self.at(j + b) != Some(s) || !(1..=2).contains(&b) {
            return None;
        }
        let k = j + b + 1;
        let c = self.run(k);
        let e = k + c;
        if self.at(e) == Some(s) && self.digit(e + 1) || self.at(e).is_some_and(|x| x.is_ascii_alphabetic()) {
            return None;
        }
        let v = |p: usize, n: usize| self.c[p..p + n].iter().collect::<String>().parse::<usize>().unwrap_or(0);
        let (mut d, mut m, y) = match (a, c) {
            (4, 1..=2) => (v(k, c), v(j, b), v(i, a)),
            (1..=2, 4) => (v(i, a), v(j, b), v(k, c)),
            (1..=2, 2) if s == '/' => (v(i, a), v(j, b), 2000 + v(k, c)),
            _ => return None,
        };
        if m > 12 && d <= 12 {
            (d, m) = (m, d);
        }
        if !(1..=31).contains(&d) || !(1..=12).contains(&m) || !(1200..=2200).contains(&y) {
            return None;
        }
        let of = if self.coll() { " " } else { " مِنْ " };
        Some((format!("{}{of}{} {}", self.day(d), self.month(m, y < 1500), self.year(y as u128, false)), e))
    }

    /// 10:30, 5:45: the hour an ordinal in MSA, with the half and the quarter by name.
    fn clock(&self, i: usize) -> Option<(String, usize)> {
        let a = self.run(i);
        if !(1..=2).contains(&a) || self.at(i + a) != Some(':') || self.run(i + a + 1) != 2 {
            return None;
        }
        let v = |p: usize, n: usize| self.c[p..p + n].iter().collect::<String>().parse::<usize>().unwrap_or(99);
        let (h, m) = (v(i, a), v(i + a + 1, 2));
        let mut e = i + a + 3;
        if h > 24 || m > 59 {
            return None;
        }
        if self.at(e) == Some(':') && self.run(e + 1) == 2 {
            e += 3;
        }
        Some((self.hour(h, m), self.half_day(e, &mut String::new())))
    }

    fn hour(&self, h: usize, m: usize) -> String {
        let h = if h == 0 || h == 24 { 12 } else { h };
        if self.coll() {
            // (the dialects count the hours to twelve: الساعة 8:45 الصبح)
            let h = if h > 12 { h - 12 } else { h };
            let mut s = number(h as u128, self.form()).unwrap_or_default();
            s.push_str(&match m {
                0 => String::new(),
                15 => " ورِبِع".into(),
                30 => " ونُصّ".into(),
                m => format!(" و{}", number(m as u128, self.form()).unwrap_or_default()),
            });
            return s;
        }
        let mut s = ordinal(h, true).unwrap_or_default();
        let f = Form { fem: true, noun: true, obl: false, coll: false, d: None };
        s.push_str(&match m {
            0 => String::new(),
            15 => " وَالرُّبْع".into(),
            30 => " وَالنِّصْف".into(),
            1 => " وَدَقِيقَة".into(),
            2 => " وَدَقِيقَتَان".into(),
            3..=10 => format!(" وَ{} دَقَائِق", number(m as u128, f).unwrap_or_default()),
            _ => format!(" وَ{} دَقِيقَة", number(m as u128, f).unwrap_or_default()),
        });
        s
    }

    /// ص / م after a clock time: its end, and the word for it in `w`.
    fn half_day(&self, e: usize, w: &mut String) -> usize {
        let k = if self.at(e) == Some(' ') { e + 1 } else { e };
        let word = match self.at(k) {
            Some('ص') => "صَبَاحًا",
            Some('م') => "مَسَاءً",
            _ => return e,
        };
        if self.at(k + 1).is_some_and(|c| c.is_alphanumeric() || super::is_mark(c)) {
            return e;
        }
        *w = format!(" {word}");
        k + 1
    }

    /// An amount of money: 25.50 dollars, 5 million dollars, one dollar, two dollars.
    fn amount(&self, n: &Num, m: &Money, scale: &str) -> String {
        let f = self.form();
        let count = |v: u128, one: &str, many: &str, fem: bool| -> String {
            match v {
                1 => format!("{one} {}", if self.coll() { if fem { "وَحْدِة" } else { "وَاحَد" } } else if fem { "وَاحِدَة" } else { "وَاحِد" }),
                2 => dual(&if fem { construct(one).trim_end_matches('ْ').to_string() } else { one.to_string() }, f),
                _ => {
                    let few = (3..=10).contains(&(v % 100));
                    format!("{} {}", number(v, Form { noun: true, fem, ..f }).unwrap_or_else(|| digits(&n.raw, self.d)), if few { many } else { one })
                }
            }
        };
        let (v3, sg) = (n.frac.is_none() && (3..=10).contains(&n.int), scale);
        let scale = SCALES.iter().find(|s| v3 && s.1 == sg).map_or(sg, |s| s.2);
        let few = scale.is_empty() && n.frac.is_none() && (3..=10).contains(&(n.int % 100));
        let adj = m.adj.map_or(String::new(), |(a, b)| format!(" {}", if few { b } else { a }));
        if !scale.is_empty() {
            let f = Form { noun: n.frac.is_none(), ..f };
            return format!("{} {scale} {}{adj}", self.plain(n, f), m.one);
        }
        match (&n.frac, m.cent) {
            (None, _) => format!("{}{adj}", count(n.int, m.one, m.many, m.fem)),
            (Some(x), Some((c1, c2))) if x.len() == 2 => {
                let c: u128 = x.parse().unwrap_or(0);
                let whole = format!("{}{adj}", count(n.int, m.one, m.many, m.fem));
                if c == 0 { whole } else { format!("{whole} {}{}", if self.coll() { "و" } else { "وَ" }, count(c, c1, c2, c1.ends_with('ة'))) }
            }
            _ => format!("{} {}{adj}", self.plain(n, f), m.one),
        }
    }

    /// The currency written at `i` (after spaces).
    fn currency(&self, i: usize) -> Option<(&'static Money, usize)> {
        let k = if self.at(i) == Some(' ') { i + 1 } else { i };
        CURRENCY.iter().find_map(|(s, m)| {
            let e = self.spelled(k, s)?;
            // the closing full stop of ر.س. belongs to the abbreviation when the sentence goes on
            let e = if s.contains('.') && self.at(e) == Some('.') && self.at(e + 1) == Some(' ') { e + 1 } else { e };
            Some((m, e))
        })
    }

    /// A million, a thousand ... written between a number and its currency.
    fn scale(&self, i: usize) -> (String, usize) {
        let (w, e) = self.after(i);
        const S: &[(&str, &str)] = &[
            ("ألف", "أَلْف"), ("الف", "أَلْف"), ("آلاف", "آلَاف"), ("الاف", "آلَاف"), ("مليون", "مِلْيُون"), ("ملايين", "مَلَايِين"), ("مليار", "مِلْيَار"),
            ("مليارات", "مِلْيَارَات"), ("بليون", "بِلْيُون"), ("بلايين", "بَلَايِين"), ("تريليون", "تِرِيلْيُون"), ("ترليون", "تِرِيلْيُون"),
        ];
        match S.iter().find(|(k, _)| *k == w) {
            Some((_, v)) => ((*v).into(), e),
            None => (String::new(), i),
        }
    }

    /// One expression that starts with a digit at `i`; writes its words and returns its end.
    fn read_number(&mut self, i: usize) -> usize {
        let (prev, attached) = self.before();
        self.case();
        // the article or a proclitic written onto the digits: الـ5, بـ10, و3
        let art = attached && matches!(prev.as_str(), "ال" | "وال" | "بال" | "فال" | "كال" | "لل" | "ولل");
        let clitic = attached && matches!(prev.as_str(), "و" | "ف" | "ب" | "ل" | "ك" | "وب" | "ول" | "فب");
        // (a space after الـ: الـ 5)
        let spaced_art = !attached && prev == "ال";
        if spaced_art {
            self.out.truncate(self.out.trim_end().len());
        }
        let (art, attached) = (art || spaced_art, attached || spaced_art);
        if clitic {
            // the vowel of the proclitic, which the tagger no longer sees as part of a word
            self.out.push(if prev.ends_with(['ب', 'ل']) { super::KASRA } else { super::FATHA });
        }
        let emit = |r: &mut Self, w: &str| {
            if attached && (art || clitic) {
                // ال + a word that begins with the linking alif or a hamza is read as written
                r.out.push_str(w);
            } else {
                r.word(w);
            }
        };
        if !attached || clitic {
            if let Some((w, e)) = self.date(i) {
                emit(self, &w);
                return e;
            }
            if let Some((w, e)) = self.clock(i) {
                let mut half = String::new();
                let start = i + self.run(i) + 3;
                self.half_day(if e > start && self.at(start) == Some(':') { start + 3 } else { start }, &mut half);
                emit(self, &format!("{w}{half}"));
                return e;
            }
        }
        // 1/2, 3/4, a/b
        if self.run(i) <= 3 && self.at(i + self.run(i)) == Some('/') && self.digit(i + self.run(i) + 1) && !attached {
            let a = self.run(i);
            let b = self.run(i + a + 1);
            let e = i + a + 1 + b;
            if b <= 3 && self.at(e) != Some('/') {
                let v = |p: usize, n: usize| self.c[p..p + n].iter().collect::<String>().parse::<u128>().unwrap_or(0);
                let (x, y) = (v(i, a), v(i + a + 1, b));
                let w = self.fraction(x, y).unwrap_or_else(|| {
                    let f = self.form();
                    format!("{} عَلَى {}", number(x, f).unwrap_or_default(), number(y, f).unwrap_or_default())
                });
                self.word(&w);
                return e;
            }
        }
        let n = self.num(i);
        let mut e = n.end;
        // a long number that starts with 0 is a phone number or a code
        let phone = n.raw.len() >= 7 && n.raw.starts_with('0') && !n.sep;
        if phone || n.int == u128::MAX {
            emit(self, &digits(&n.raw, self.d));
            return e;
        }
        let whole = n.frac.is_none();
        // percent
        let pc = if self.at(e) == Some(' ') { e + 1 } else { e };
        if self.at(pc) == Some('%') {
            let w = format!("{} {}", self.plain(&n, self.form()), super::symbol_in('%', self.d).unwrap_or_default());
            emit(self, &w);
            return pc + 1;
        }
        // money: the sign after the number, or after a scale word
        let (scale, se) = self.scale(e);
        if let Some((m, ce)) = self.currency(se).filter(|_| se == e || !scale.is_empty()) {
            let w = self.amount(&n, m, &scale);
            emit(self, &w);
            return ce;
        }
        // 5 مليون is read with the plural: xamsat malaːjiːn
        if whole && se > e && (2..=10).contains(&n.int) {
            if let Some((_, one, many)) = SCALES.iter().find(|s| s.1 == scale) {
                let w = if n.int == 2 { dual(one, self.form()) } else { format!("{} {many}", number(n.int, Form { noun: true, ..self.form() }).unwrap_or_default()) };
                emit(self, &w);
                return se;
            }
        }
        // a range: 20-30, 1990-2000
        let dash = self.at(e).filter(|c| matches!(c, '-' | '–' | '—')).map(|_| e + 1);
        let dash = dash.or_else(|| (self.at(e) == Some(' ') && matches!(self.at(e + 1), Some('-' | '–')) && self.at(e + 2) == Some(' ')).then_some(e + 3));
        if let Some(k) = dash.filter(|&k| self.digit(k) && whole && !art) {
            let m = self.num(k);
            let chain = matches!(self.at(m.end), Some('-' | '–')) && self.digit(m.end + 1);
            if m.int > n.int && !chain && m.frac.is_none() && !m.raw.starts_with('0') && !n.raw.starts_with('0') && !(self.at(m.end) == Some(':')) {
                let years = |v: u128| (1000..=2200).contains(&v);
                let w = if years(n.int) && years(m.int) && !n.sep { self.year(n.int, false) } else { self.plain(&n, self.form()) };
                emit(self, &w);
                if self.result() {
                    self.out.push(' ');
                    return self.read_number(k);
                }
                self.word(if self.coll() { "لَ" } else { "إِلَى " });
                return if self.coll() { self.join_range(k) } else { self.read_number(k) };
            }
        }
        // units
        let uk = if self.at(e) == Some(' ') { e + 1 } else { e };
        let year_like = whole && !n.sep && (1000..=2200).contains(&n.int);
        if let Some((u, ue)) = UNITS.iter().find_map(|u| self.spelled(uk, u.0).map(|x| (u, x))) {
            // 2024م, 1445هـ: the calendar
            let hour = matches!(prev.trim_start_matches('و'), "الساعة" | "للساعة");
            if !(u.0 == "م" && hour) && !(u.0 == "م" && year_like && (uk == e || matches!(prev.as_str(), "عام" | "سنة" | "العام" | "لعام" | "لسنة"))) {
                let one = u.0 != "غ" || uk == e || !self.coll();
                if one {
                    let m = Money { one: u.1, many: u.2, fem: u.3, adj: None, cent: None };
                    let mut w = self.amount(&n, &m, "");
                    let few = whole && (3..=10).contains(&(n.int % 100));
                    w.push_str(if few && u.4 == " مُرَبَّع" { " مُرَبَّعَة" } else if few && u.4 == " مُكَعَّب" { " مُكَعَّبَة" } else { u.4 });
                    emit(self, &w);
                    return ue;
                }
            }
        }
        let next = self.after(e).0;
        if year_like || whole && (100..1000).contains(&n.int) && self.at(uk) == Some('ه') {
            let end = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric());
            let after = match self.at(uk) {
                Some('م') if end(self.at(uk + 1)) => Some(("مِيلَادِي", uk + 1)),
                Some('ه') if end(self.at(uk + 1)) => Some(("هِجْرِي", uk + 1)),
                _ => None,
            };
            let fem = matches!(prev.trim_start_matches(['و', 'ل', 'ب']), "سنة" | "السنة");
            if let Some((w, ue)) = after {
                let y = self.year(n.int, fem);
                emit(self, &format!("{y} {w}"));
                return ue;
            }
            let ctx = fem || matches!(prev.trim_start_matches(['و', 'ل', 'ب']), "عام" | "العام" | "عامي" | "في" | "منذ" | "حتى" | "بين" | "إلى" | "الى" | "من" | "قبل" | "بعد" | "سنوات" | "أعوام")
                || MONTH_WORDS.contains(&prev.as_str()) || self.after_month();
            // عام before its year is ʕaːm, not the adjective ʕaːmm
            if prev.ends_with("عام") && !attached && self.out.trim_end().ends_with("عام") {
                let k = self.out.trim_end().len() - "ام".len();
                self.out.insert(k, super::FATHA);
            }
            // مارس before its year is the month, not the verb "practised"
            if prev == "مارس" && !attached && self.out.trim_end().ends_with("مارس") && !self.coll() {
                let k = self.out.trim_end().len() - "مارس".len();
                self.out.replace_range(k..k + "مارس".len(), "مَارِس");
            }
            if ctx && !COUNT_M.contains(&next.as_str()) && !COUNT_F.contains(&next.as_str()) {
                let y = self.year(n.int, fem);
                emit(self, &y);
                return e;
            }
        }
        // ordinals (MSA): the hour, the day of a month, al-qarn 21, a noun with the article before الـ5
        if whole && !n.sep && (1..=24).contains(&n.int) && matches!(prev.trim_start_matches('و'), "الساعة" | "للساعة") {
            self.word(&self.hour(n.int as usize, 0));
            let mut half = String::new();
            e = self.half_day(e, &mut half);
            self.out.push_str(&half);
            return e;
        }
        if whole && !self.coll() && !n.sep && (1..=100).contains(&n.int) {
            let k = n.int as usize;
            if MONTH_WORDS.contains(&next.as_str()) && k <= 31 && !attached {
                if let Some(w) = ordinal(k, false) {
                    self.word(&w);
                    self.word("مِنْ");
                    return e;
                }
            }
            let noun = if art { self.noun_before_article() } else { prev.clone() };
            let gender = if ORDINAL_M.contains(&noun.as_str()) {
                Some(false)
            } else if ORDINAL_F.contains(&noun.as_str()) {
                Some(true)
            } else if art && noun.starts_with("ال") && noun.chars().count() > 4 && !COUNT_M.contains(&next.as_str()) && !COUNT_F.contains(&next.as_str()) && !next.ends_with("ات") {
                Some(noun.ends_with(['ة', 'ى']))
            } else {
                None
            };
            if let Some(w) = gender.and_then(|g| ordinal(k, g)) {
                if art {
                    // the ordinal brings its own article
                    let keep = self.out.trim_end().len() - "ال".len();
                    self.out.truncate(keep);
                    self.out.push_str(&w);
                } else {
                    self.word(&w);
                }
                return e;
            }
        }
        let f = self.counted(&n, e, &prev);
        let w = self.plain(&n, f);
        emit(self, &w);
        e
    }

    /// Is the number part of the result of a match (faːz 2-1), which is read without "to"?
    fn result(&self) -> bool {
        let t: Vec<&str> = self.out.split_whitespace().rev().take(8).collect();
        const W: &[&str] = &["نتيج", "فاز", "فوز", "خسر", "خسار", "هزيم", "هزم", "تعادل", "تغلب", "تقدم", "انتصر", "مبارا", "الشوط"];
        t.iter().any(|w| { let b: String = w.chars().filter(|&c| !super::is_mark(c)).collect(); W.iter().any(|x| b.contains(x)) })
    }

    /// The form of a number before what follows it at `e`: xamsat ʔajjaːm, xams sanawaːt, xams ʕaʃrat sana.
    fn counted(&self, n: &Num, e: usize, prev: &str) -> Form {
        let (whole, next) = (n.frac.is_none(), self.after(e).0);
        let mut f = self.form();
        if whole && !next.is_empty() && !NUMBERED.contains(&prev) && !next.starts_with("ال") {
            let few = (3..=10).contains(&(n.int % 100));
            let listed = |t: &[&str]| t.contains(&next.as_str());
            if (few || n.int == 2) && (listed(COUNT_M) || listed(COUNT_F) || next.ends_with("ات") && next.chars().count() > 3) {
                // (2 is no construct: iθnataːn banaːt)
                f.noun = few;
                f.fem = !listed(COUNT_M);
            } else if !few && n.int >= 11 && self.at(e) == Some(' ') && n.int % 100 != 1 && n.int % 100 != 2 {
                // the counted noun is a singular here: one in ة is feminine (θalaːθa ʕaʃrata tˤaːliba)
                if next.ends_with('ة') || SCALE.contains(&next.as_str()) {
                    (f.noun, f.fem) = (true, next.ends_with('ة'));
                } else if COUNT_ONE.contains(&next.as_str()) {
                    f.noun = true;
                }
            }
        }
        f
    }

    /// The end of a range in the dialects, with la- written onto it (la-tlaːtiːn).
    fn join_range(&mut self, k: usize) -> usize {
        let m = self.num(k);
        let pc = if self.at(m.end) == Some(' ') { m.end + 1 } else { m.end };
        let w = self.plain(&m, self.counted(&m, m.end, ""));
        self.out.push_str(&w);
        if self.at(pc) == Some('%') {
            self.word(super::symbol_in('%', self.d).unwrap_or_default());
            return pc + 1;
        }
        m.end
    }

    /// The noun before a detached or attached article (القرن الـ21).
    fn noun_before_article(&self) -> String {
        let t = self.out.trim_end().strip_suffix("ال").unwrap_or("").trim_end_matches(' ');
        let w: String = t.chars().rev().take_while(|&c| is_ar(c)).filter(|&c| !super::is_mark(c)).collect();
        w.chars().rev().collect()
    }

    /// Is the word before the number the second word of a month (كانون الأول 2024)?
    fn after_month(&self) -> bool {
        let mut w = self.out.split_whitespace().rev().map(|w| w.chars().filter(|&c| !super::is_mark(c)).collect::<String>());
        matches!(w.next().as_deref(), Some("الأول" | "الثاني" | "التاني" | "الآخر" | "الاول" | "الأولى" | "الآخرة")) && w.next().is_some_and(|m| matches!(m.as_str(), "كانون" | "تشرين" | "ربيع" | "جمادى"))
    }

    fn fraction(&self, a: u128, b: u128) -> Option<String> {
        Some(
            match (a, b, self.coll()) {
                (1, 2, false) => "نِصْف",
                (1, 2, true) => "نُصّ",
                (1, 3, false) => "ثُلُث",
                (1, 3, true) => "تِلْت",
                (2, 3, false) => "ثُلُثَان",
                (2, 3, true) => "تِلْتِيْن",
                (1, 4, false) => "رُبُع",
                (1, 4, true) => "رِبِع",
                (3, 4, false) => "ثَلَاثَةُ أَرْبَاع",
                (3, 4, true) => "تْلَت رْبَاع",
                (1, 5, false) => "خُمْس",
                (1, 8, false) => "ثُمْن",
                (1, 10, false) => "عُشْر",
                _ => return None,
            }
            .into(),
        )
    }

    /// Titles and other written abbreviations at a word start.
    fn abbreviation(&mut self, i: usize) -> Option<usize> {
        if i > 0 && crate::chars::letter_or_number(self.c[i - 1]) || i > 0 && super::is_mark(self.c[i - 1]) || i > 0 && self.c[i - 1] == '.' {
            return None;
        }
        for (s, w) in DOTTED {
            if let Some(e) = self.spelled(i, s) {
                self.word(w);
                return Some(if self.at(e) == Some('.') { e + 1 } else { e });
            }
        }
        for s in ["إلخ", "الخ"] {
            if let Some(e) = self.spelled(i, s) {
                self.word("إِلَى آخِرِه");
                return Some(e);
            }
        }
        // د. أحمد, د/ أحمد, م. سامي: a title before a name
        let name = |k: usize| self.at(k).is_some_and(|c| ('\u{0621}'..='\u{064A}').contains(&c)) && self.at(k + 1).is_some_and(is_ar);
        let k = if self.at(i + 2) == Some(' ') { i + 3 } else { i + 2 };
        if matches!(self.at(i + 1), Some('.' | '/')) && name(k) {
            let w = match self.at(i)? {
                'د' => "دُكْتُور",
                'م' => "مُهَنْدِس",
                _ => return None,
            };
            self.word(w);
            self.out.push(' ');
            return Some(k);
        }
        None
    }

    fn read(mut self) -> String {
        let mut i = 0;
        // the end of the last text without spaces that was looked at, and one after its last `@` or `://`
        let (mut end, mut mark) = (0, 0);
        while i < self.c.len() {
            let c = self.c[i];
            let prev = i.checked_sub(1).map(|k| self.c[k]);
            // web and mail addresses are left as they are
            if c.is_ascii_alphanumeric() && prev.is_none_or(|p| !p.is_ascii_alphanumeric()) {
                if i >= end {
                    end = i + self.c[i..].iter().take_while(|x| x.is_ascii_graphic()).count();
                    mark = (i..end).rev().find(|&k| self.c[k] == '@' || self.c[k..end].starts_with(&[':', '/', '/'])).map_or(0, |k| k + 1);
                }
                if mark > i || self.c[i..end].starts_with(&['w', 'w', 'w', '.']) {
                    self.out.extend(&self.c[i..end]);
                    i = end;
                    continue;
                }
            }
            // digits inside a Latin word or code (A4, covid19) are left to the English reader
            let free = !prev.is_some_and(|p| p.is_ascii_alphabetic() || p.is_ascii_digit());
            if c.is_ascii_digit() && free {
                let latin = self.at(i + self.run(i)).is_some_and(|x| x.is_ascii_alphabetic());
                if latin && self.currency(i + self.run(i)).is_none() {
                    while self.at(i).is_some_and(|x| x.is_ascii_alphanumeric()) {
                        self.out.push(self.c[i]);
                        i += 1;
                    }
                    continue;
                }
                i = self.read_number(i);
                if self.at(i).is_some_and(|x| x.is_alphanumeric()) {
                    self.out.push(' ');
                }
                continue;
            }
            // a currency sign before its number, also %50
            if !c.is_alphanumeric() || c.is_ascii_uppercase() && free {
                if let Some((m, e)) = CURRENCY.iter().filter(|x| !x.0.contains('.')).find_map(|(s, m)| self.spelled(i, s).or_else(|| (*s == "US$" && self.c[i..].starts_with(&['U', 'S', '$'])).then_some(i + 3)).map(|e| (m, e))) {
                    let k = if self.at(e) == Some(' ') { e + 1 } else { e };
                    if self.digit(k) {
                        self.case();
                        let n = self.num(k);
                        let (scale, se) = self.scale(n.end);
                        let w = self.amount(&n, m, &scale);
                        self.word(&w);
                        i = se;
                        continue;
                    }
                    if !c.is_ascii_alphabetic() {
                        // a sign on its own: its name
                        self.word(m.one);
                        if self.at(e).is_some_and(crate::chars::letter_or_number) {
                            self.out.push(' ');
                        }
                        i = e;
                        continue;
                    }
                }
            }
            if c == '%' && self.digit(i + 1) && !prev.is_some_and(|p| p.is_ascii_digit()) {
                self.case();
                let n = self.num(i + 1);
                let w = format!("{} {}", self.plain(&n, self.form()), super::symbol_in('%', self.d).unwrap_or_default());
                self.word(&w);
                i = n.end;
                continue;
            }
            if let Some((a, b)) = match c {
                '½' => Some((1, 2)),
                '⅓' => Some((1, 3)),
                '⅔' => Some((2, 3)),
                '¼' => Some((1, 4)),
                '¾' => Some((3, 4)),
                _ => None,
            } {
                let w = self.fraction(a, b).unwrap_or_default();
                // 2½: two and a half
                let after_number = prev.is_some_and(|p| p.is_ascii_digit()) || prev == Some(' ') && i > 1 && self.c[i - 2].is_ascii_digit();
                let joined = if after_number { if self.coll() { "و" } else { "وَ" } } else { "" };
                self.word(&format!("{joined}{w}"));
                i += 1;
                if self.at(i).is_some_and(crate::chars::letter_or_number) {
                    self.out.push(' ');
                }
                continue;
            }
            // +966 50 123 4567: digit by digit, a pause between the groups
            if c == '+' && self.digit(i + 1) && !self.out.trim_end().ends_with(is_ar) {
                let mut k = i + 1;
                let mut groups: Vec<String> = Vec::new();
                while self.digit(k) {
                    let n = self.run(k);
                    groups.push(self.c[k..k + n].iter().collect());
                    k += n;
                    if matches!(self.at(k), Some(' ' | '-')) && self.digit(k + 1) {
                        k += 1;
                    }
                }
                if groups.iter().map(String::len).sum::<usize>() >= 8 {
                    let w = groups.iter().map(|g| digits(g, self.d)).collect::<Vec<_>>().join("، ");
                    self.word(&format!("زَائِد {w}"));
                    i = k;
                    continue;
                }
            }
            // a minus sign before a number
            if matches!(c, '-' | '\u{2212}') && self.digit(i + 1) && prev.is_none_or(|p| p.is_whitespace() || matches!(p, '(' | '[' | '"' | '«' | '=' | ':')) {
                let before = self.c[..i].iter().rev().find(|x| !x.is_whitespace());
                if !before.is_some_and(|x| x.is_ascii_digit()) {
                    self.word(super::minus_word(self.d));
                    i += 1;
                    continue;
                }
            }
            let sign = match c {
                '=' => Some("يُسَاوِي"),
                '×' => Some("ضَرْب"),
                '÷' => Some("عَلَى"),
                '+' if prev.is_some_and(|p| p == ' ' || p.is_ascii_digit()) => Some("زَائِد"),
                _ => None,
            };
            if let Some(w) = sign {
                self.word(w);
                if self.at(i + 1) != Some(' ') {
                    self.out.push(' ');
                }
                i += 1;
                continue;
            }
            // & between Arabic words is wa-
            if c == '&' && self.out.trim_end().ends_with(is_ar) && self.at(i + 1) == Some(' ') && self.at(i + 2).is_some_and(is_ar) {
                self.out.push_str(if self.coll() { "و" } else { "وَ" });
                i += 2;
                continue;
            }
            if ('\u{0621}'..='\u{064A}').contains(&c) {
                if let Some(e) = self.abbreviation(i) {
                    i = e;
                    continue;
                }
            }
            self.out.push(c);
            i += 1;
        }
        self.out
    }
}

/// `text` (as `normalize` returns it) with its numbers, dates, times, amounts, units and abbreviations written out
/// in vowelled words.
pub fn expand(text: &str, d: Dialect) -> Cow<'_, str> {
    if !wanted(text) {
        return text.into();
    }
    let c: Vec<char> = crate::chars::vec(&text);
    Reader { c: &c, d, out: String::with_capacity(text.len() * 2), obl: false }.read().into()
}

/// Cardinal number words without context (`num.rs`), one entry per word.
pub fn cardinal(n: u128, d: Dialect) -> Vec<String> {
    let f = Form::of(d);
    match number(n, f) {
        Some(w) => w.split(' ').map(String::from).collect(),
        None => digits(&n.to_string(), d).split(' ').map(String::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of `t` without their marks.
    fn bare(t: &str, d: Dialect) -> String {
        expand(&super::super::normalize(t), d).chars().filter(|&c| !super::super::is_mark(c)).collect()
    }
    fn msa(t: &str) -> String {
        bare(t, Dialect::Msa)
    }
    fn sy(t: &str) -> String {
        bare(t, Dialect::Syrian)
    }

    #[test]
    fn construct_in_the_spelling_of_a_text() {
        assert_eq!(super::construct_as("خَمْسَتْ كِيلُومِتْرَات وَمِئَتْ", true).as_deref(), Some("خَمْسَةْ كِيلُومِتْرَات وَمِئَةْ"));
        assert_eq!(super::construct_as("خَمْسَةْ كِيلُومِتْرَات", false).as_deref(), Some("خَمْسَتْ كِيلُومِتْرَات"));
        assert_eq!(super::construct_as("كَتَبَتْ مَدْرَسَةْ", false).as_deref(), Some("كَتَبَتْ مَدْرَسَةْ"));
    }

    #[test]
    fn large_numbers() {
        assert_eq!(msa("1234567890"), "مليار ومئتان وأربعة وثلاثون مليون وخمسمئة وسبعة وستون ألف وثمانمئة وتسعون");
        assert_eq!(msa("3000000000000"), "ثلاثت تريليونات");
        assert_eq!(msa("2000000000"), "ملياران");
        assert_eq!(msa("1,234,567"), msa("1234567"));
        assert_eq!(msa("5 مليون شخص"), "خمست ملايين شخص");
        assert_eq!(sy("100000"), "ميت ألف");
    }

    #[test]
    fn dialect_number_words() {
        let say = |n: u128, d: Dialect| cardinal(n, d).iter().map(|w| crate::ar::word_in(w, d).replace('ˈ', "")).collect::<Vec<_>>().join(" ");
        assert_eq!(say(2, Dialect::Syrian), "tneːn");
        assert_eq!(say(11, Dialect::Egyptian), "ħidaːʃar");
        assert_eq!(say(300, Dialect::Egyptian), "tultumijja");
        assert_eq!(say(2, Dialect::Moroccan), "ʒuːʒ");
        assert_eq!(say(22, Dialect::Moroccan), "tniːn wʕəʃriːn");
        assert_eq!(say(12, Dialect::Moroccan), "tˤnaːʃ");
        assert_eq!(say(2, Dialect::Tunisian), "zuːz");
        assert_eq!(say(3, Dialect::Tunisian), "tleːθa");
        assert_eq!(say(3, Dialect::Najdi), "θalaːθa");
        assert_eq!(say(3, Dialect::Hijazi), "talaːta");
    }

    #[test]
    fn number_agrees_with_what_it_counts() {
        assert_eq!(expand("5 أيام", Dialect::Msa), "خَمْسَتْ أيام");
        assert_eq!(expand("5 سنوات", Dialect::Msa), "خَمْس سنوات");
        assert_eq!(msa("15 سنة"), "خمس عشرت سنة");
        assert_eq!(msa("في 20 دولة"), "في عشرين دولة");
        assert_eq!(msa("بـ50"), msa("ب50"));
        assert_eq!(msa("ب50"), "بخمسين");
        assert_eq!(sy("5 أيام"), "خمس أيام");
        assert_eq!(msa("2 بنات"), "اثنتان بنات");
        assert_eq!(msa("3 مرات"), "ثلاث مرات");
        assert_eq!(msa("12 مجلة"), "اثنتا عشرت مجلة");
        assert_eq!(msa("13 طالبة"), "ثلاث عشرت طالبة");
        assert_eq!(expand("6 كتب", Dialect::Msa).matches('\u{064E}').count(), 1);
    }

    #[test]
    fn money() {
        assert_eq!(msa("$50"), msa("50$"));
        assert_eq!(msa("$50"), "خمسون دولار");
        assert_eq!(msa("5 مليون$"), "خمست ملايين دولار");
        assert_eq!(msa("€25.50"), "خمسة وعشرون يورو وخمسون سنت");
        assert_eq!(msa("100 ر.س"), "مئت ريال سعودي");
        assert_eq!(msa("3 ج.م"), "ثلاثت جنيهات مصرية");
        assert_eq!(msa("2 ل.ل"), "ليرتان لبنانية");
    }

    #[test]
    fn percent_and_units() {
        assert_eq!(msa("25%"), "خمسة وعشرون بالمئة");
        assert_eq!(msa("%25"), msa("25%"));
        assert_eq!(msa("بنسبة 25%"), "بنسبة خمسة وعشرين بالمئة");
        assert_eq!(msa("120 كم/س"), "مئة وعشرون كيلومتر في الساعة");
        assert_eq!(msa("5 كم"), "خمست كيلومترات");
        assert_eq!(msa("37°"), "سبع وثلاثون درجة");
    }

    #[test]
    fn dates_and_years() {
        let d = "الثاني عشر من مايو ألفين وأربعة وعشرين";
        for t in ["12/5/2024", "12-05-2024", "2024-05-12", "12.5.2024"] {
            assert_eq!(msa(t), d, "{t}");
        }
        assert_eq!(sy("12/5/2024"), "طنعش أيار ألفين وأربعة وعشرين");
        assert_eq!(msa("12/9/1445"), "الثاني عشر من رمضان ألف وأربعمئة وخمسة وأربعين");
        assert_eq!(msa("عام 1990"), "عام ألف وتسعمئة وتسعين");
        assert_eq!(msa("سنة 2024"), "سنة ألفين وأربع وعشرين");
        assert_eq!(msa("1990-1995"), "ألف وتسعمئة وتسعين إلى ألف وتسعمئة وخمسة وتسعين");
        assert_eq!(msa("2024م"), "ألفين وأربعة وعشرين ميلادي");
        assert_eq!(msa("15 مايو"), "الخامس عشر من مايو");
    }

    #[test]
    fn clock_times_and_ordinals() {
        assert_eq!(msa("الساعة 5:45"), "الساعة الخامسة وخمس وأربعون دقيقة");
        assert_eq!(msa("الساعة 10:30"), "الساعة العاشرة والنصف");
        assert_eq!(msa("الساعة 3 م"), "الساعة الثالثة مساء");
        assert_eq!(sy("الساعة 10:30"), "الساعة عشرة ونص");
        assert_eq!(msa("القرن الـ21"), msa("القرن ال21"));
        assert_eq!(msa("القرن 21"), "القرن الحادي والعشرين");
        assert_eq!(msa("المادة 5"), "المادة خمسة");
    }

    #[test]
    fn ranges_fractions_signs() {
        assert_eq!(msa("20-30"), "عشرون إلى ثلاثين");
        assert_eq!(sy("20-30"), "عشرين لتلاتين");
        // a result is no range
        assert!(!msa("خسر 1-3").contains("إلى"));
        assert_eq!(msa("½"), "نصف");
        assert_eq!(msa("2½"), "اثنان ونصف");
        assert_eq!(msa("3/4"), "ثلاثة أرباع");
        assert_eq!(msa("5 + 3 = 8"), "خمسة زائد ثلاثة يساوي ثمانية");
        assert_eq!(msa("-5"), "سالب خمسة");
        assert_eq!(msa("0501234567"), "صفر خمسة صفر واحد اثنان ثلاثة أربعة خمسة ستة سبعة");
    }

    #[test]
    fn titles_and_text_without_numbers() {
        assert_eq!(msa("د. أحمد"), "دكتور أحمد");
        assert_eq!(msa("انتهى د."), "انتهى د.");
        for t in ["كتب الولد", "http://example.com/2024/05/12", "a5@b.com", "A4"] {
            assert_eq!(msa(t), t);
        }
    }

    #[test]
    fn expansion_is_stable() {
        for t in ["12/5/2024 الساعة 5:45", "$50", "القرن الـ21", "1/2", "د. أحمد", "20-30%"] {
            let once = expand(t, Dialect::Msa).into_owned();
            assert_eq!(expand(&once, Dialect::Msa), once);
        }
    }
}
