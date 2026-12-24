//! Armenian grapheme-to-phoneme: Eastern Armenian (Yerevan standard) in the Armenian script. Rules only.
//!
//! The orthography is close to phonemic. Notation follows espeak-ng's `hy` voice: `a e i o u ə`,
//! aspirates `tʰ kʰ pʰ tsʰ tʃʰ` (թ ք փ ց չ), plain `t k p ts tʃ` (տ կ պ ծ ճ), voiced `b d ɡ dz dʒ` (բ դ գ
//! ձ ջ), `ʀ` for ղ (espeak's symbol), `ɹ` for ր before a vowel and `r` elsewhere (espeak writes
//! ռ `r` always), `ɪ` for յ after a vowel (`ձայն` dzˈaɪn) and `j` elsewhere, `vo` for a word-initial ո and
//! `je` for a word-initial ե, ու as `u`, և as `ev` (`jev` word-initially and after a vowel).
//!
//! Stress (`ˈ` before the vowel): the last syllable whose vowel is not ə, so the article -ը, the possessives -ս -դ and
//! every inserted schwa stay outside it (մեկը mˈekə). Exceptions: -իա (Գերմանիա ɡermˈania), ordinals in -երորդ
//! (վեցերորդ vˈetsʰeɹortʰ) and a short list of adverbs and names. `ˌ` stands on every odd syllable (1st, 3rd, ...) up to
//! but not including the penultimate.
//!
//! Schwa: Armenian writes no vowel in most consonant clusters. The insertion follows a syllable template
//! worked out on Wiktionary's transcriptions (development split): an onset of one consonant (plus j) and a
//! coda of falling sonority: գրտնակ ɡərtnˈak, պղնձարջասպ pəʀəndz-, ակնկալիք akənkalˈikʰ, համր hˈaməɹ, սառն sˈarən. A
//! sibilant before a stop needs none at the start of a word (ստանալ), nor do the clusters of recent loans (պրոտոն,
//! Ֆրանսիա). A root that begins with a schwa keeps it in a compound (լուսանկար lusanəkˈar).
//!
//! Voicing: the letters բ դ գ ձ ջ are voiceless aspirates in a closed set of roots (հոգի hokʰˈi, կենդանի kentʰanˈi, մեջ
//! mˈetʃʰ, օձ ˈotsʰ), listed below from general knowledge of the language; դ and ձ after ր are so by default (վարդ
//! vˈartʰ), with the exceptions listed. ղ is χ before a voiceless consonant, վ is f there (Մովսես mofsˈes).
//! ի before a vowel is `j` after the first syllable (ֆրանսիացի fɹansjatsʰˈi), a vowel in it (միակ miˈak) and in final -իա.

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "ստորակետ";
pub const LETTERS: Option<&[&str; 26]> = None;

fn base(c: char) -> Option<&'static str> {
    Some(match c.to_lowercase().next()? {
        'ա' => "a",
        'բ' => "b",
        'գ' => "ɡ",
        'դ' => "d",
        'ե' => "e",
        'զ' => "z",
        'է' => "e",
        'ը' => "ə",
        'թ' => "tʰ",
        'ժ' => "ʒ",
        'ի' => "i",
        'լ' => "l",
        'խ' => "χ",
        'ծ' => "ts",
        'կ' => "k",
        'հ' => "h",
        'ձ' => "dz",
        'ղ' => "ʀ",
        'ճ' => "tʃ",
        'մ' => "m",
        'յ' => "j",
        'ն' => "n",
        'շ' => "ʃ",
        'ո' => "o",
        'չ' => "tʃʰ",
        'պ' => "p",
        'ջ' => "dʒ",
        'ռ' => "r",
        'ս' => "s",
        'վ' => "v",
        'տ' => "t",
        'ր' => "ɹ",
        'ց' => "tsʰ",
        'ւ' => "v",
        'փ' => "pʰ",
        'ք' => "kʰ",
        'օ' => "o",
        // Western էօ
        'œ' => "œ",
        'ֆ' => "f",
        _ => return None,
    })
}

fn is_vowel(p: &str) -> bool {
    matches!(p, "a" | "e" | "i" | "o" | "u" | "ʏ" | "œ" | "ə" | "ɪ")
}

/// Roots written with a voiced letter and read with a voiceless aspirate, each with its spelling by sound. `^` binds the
/// root to the start of the word, `$` to its end.
#[rustfmt::skip]
const ASPIRATED: &[(&str, &str)] = &[
    // բ
    ("հակոբ", "հակոփ"), ("սերոբ", "սերոփ"), ("քերոբ", "քերոփ"), ("^խաբել", "խափել"), ("^խաբե", "խափե"), ("^խաբվ", "խափվ"), ("^խաբն", "խափն"), ("^խաբու", "խափու"), ("շաբաթ", "շափաթ"), ("շաբթ", "շափթ"), ("գաբրիել", "գափրիել"), ("^իբր", "իփր"), ("համբույր", "համփույր"), ("համբյուր", "համփյուր"),
    ("համբուր", "համփուր"), ("համբեր", "համփեր"), ("^երբ", "երփ"), ("սուրբ", "սուրփ"), ("^սրբ", "սրփ"), ("նուրբ", "նուրփ"), ("^նրբ", "նրփ"), ("լիրբ", "լիրփ"), ("^լրբ", "լրփ"), ("ուրբաթ", "ուրփաթ"), ("^հարբ", "հարփ"),
    ("^դարբին", "դարփին"), ("^արբ", "արփ"), ("^որբ", "որփ"), ("ձերբ", "ձերփ"), ("վամբ$", "վամփ"), ("մամբ$", "մամփ"), ("յամբ$", "յամփ"), ("բխ", "փխ"),
    // գ
    ("^ձգ", "ձք"), ("աձգ", "աձք"), ("ձիգ", "ձիք"), ("օգն", "օքն"), ("օգտ", "օքտ"), ("օգուտ", "օքուտ"), ("^հոգ", "հոք"), ("ահոգ", "ահոք"), ("^թագ", "թաք"), ("^ծագ", "ծաք"), ("ածագ", "ածաք"), ("հագնվ", "հաքնվ"), ("^հագ", "հաք"), ("^զուգ", "զուք"), ("^զույգ", "զույք"),
    ("վարագույր", "վարաքույր"), ("^տագր", "տաքր"), ("^տեգ", "տեք"), ("գրիգոր", "գրիքոր"), ("^էգ", "էք"), ("կարագ", "կարաք"), ("^մուգ", "մուք"), ("պատարագ", "պատարաք"), ("^ձագ", "ձաք"), ("^ճիգ", "ճիք"), ("^ճգն", "ճքն"), ("^սուգ", "սուք"), ("^սգ", "սք"),
    ("գոգ$", "գոք"), ("^ոգ", "ոք"), ("^թարգման", "թարքման"), ("նորոգ", "նորոք"), ("^գգվ", "գքվ"), ("^ավագ", "ավաք"), ("նժույգ", "նժույք"), ("^շոգ", "շոք"), ("^սագ$", "սաք"), ("^կարգ", "կարք"), ("ակարգ", "ակարք"), ("^միրգ", "միրք"), ("^մրգ", "մրք"), ("գևորգ", "գևորք"), ("^երգ", "երք"),
    ("ողբերգ", "ողբերք"), ("կատակերգ", "կատակերք"), ("այլերգ", "այլերք"), ("^մեներգ", "մեներք"), ("վերջերգ", "վերջերք"), ("պարերգ", "պարերք"), ("^մարգար", "մարքար"), ("^մարգագ", "մարքագ"), ("^սարգ", "սարք"), ("արգել", "արքել"), ("^արգելք", "արքելք"),
    // դ
    ("^օդ", "օթ"), ("վառոդ", "վառոթ"), ("սեդրակ", "սեթրակ"), ("անդադար", "անդաթար"), ("ընդուն", "ընթուն"), ("ընդամ", "ընթամ"), ("ընդհան", "ընթհան"), ("ընդարձ", "ընթարձ"), ("ընդարմ", "ընթարմ"), ("ընդմեջ", "ընթմեջ"), ("խնդր", "խնթր"), ("խնդիր", "խնթիր"),
    ("կենդան", "կենթան"), ("^անդամ", "անթամ"), ("անանդամ", "անանթամ"), ("^դադար", "դաթար"), ("^գդալ", "գթալ"), 
    // ձ
    ("^օձ", "օց"), ("դեղձ", "դեղց"),
    // ջ
    ("առաջ", "առաչ"), ("մեջ", "մեչ"), ("միջ", "միչ"), ("^աջ$", "աչ"), ("^աջի", "աչի"), ("^աջլ", "աչլ"), ("^աջակ", "աչակ"), ("^իջն", "իչն"), ("^իջե", "իչե"), ("^իջա", "իչա"), ("^զղջ", "զղչ"), ("զիջ", "զիչ"), ("ոջիլ", "ոչիլ"), ("առջ", "առչ"), ("քրոջ", "քրոչ"), ("ողջ", "ողչ"), ("աղջիկ", "աղչիկ"), ("աղջկ", "աղչկ"), ("^վերջ", "վերչ"), ("ավերջ", "ավերչ"), ("անվերջ", "անվերչ"), ("^արջ", "արչ"), ("^թրջ", "թրչ"), ("^քրջ", "քրչ"), ("թուրջ", "թուրչ"),
];

/// Roots that keep d or dz after ր.
#[rustfmt::skip]
const VOICED_AFTER_R: &[&str] = &[
    "հորդա", "նարդի", "սարդ", "հրդեհ", "քուրդ", "^քրդ", "խլուրդ", "^լորդ", "^կորդ", "ակորդ", "ռեկորդ", "^նորդ", "ուրդիս", "^գերդաստ", "^արդի$", "^արդիա", "բորդ", "^հարդ", "հորդոր", "խարդախ", "լոմբարդ", "կարդինալ", "քարդաշ", "ռիչարդ", "^հորդ$", "մակարդ", "թակարդ", "կախարդ", "դղրդ", "դղիրդ", "դղորդ", "ֆորդ", "^խորդ", "^դարդ", "բարդի", "ուրդու", "երդամ", "վերդի", "^ներդ", "արդյամբ",
    "արձան", "արձագ", "մորձ", "հերձ", "լորձ", "ձորձ", "ուղերձ", "մերձ", "քուրձ", "խոլորձ",
];

/// Roots beginning with a schwa syllable, which they keep after the linking vowel of a compound.
#[rustfmt::skip]
const SCHWA_ROOTS: &[&str] = &[
    "մտած", "մտութ", "նկար", "նշան", "նմուշ", "նման", "գնաց", "բնակ", "պտուղ", "պտուկ", "պզուկ", "ծծիչ", "թթու", "թթվ", "պսակ", "կշիռ", "սխալ", "սրահ", "զրույց", "հրավեր", "հրեշ", "վճար", "վթար", "նվեր", "նվագ", "նվաճ", "գլուխ", "գլոր", "բլիթ", "դրամ", "քրոջ",
    "շքեղ", "շփոթ", "շփակ", "խցիկ", "խնամ", "մթերք", "մղում", "մղձ", "գրպան", "խնձոր", "ջրվեժ",
];

/// Starts of loans whose first cluster has no schwa, besides ֆլ ֆր, պր- and the clusters of sibilant and stop.
#[rustfmt::skip]
const LOAN_STARTS: &[&str] = &[
    "գրան", "գրեն", "գրեյ", "գրավիտ", "գրոս", "գրիգ", "գրիք", "գրիժ", "գլադ", "գլաս", "գլեն", "գլյ", "դրամատ", "դրասխ", "կրիկ", "կրեդ", "կրեմ", "կրեո", "կրեա", "կրես", "կրաս", "կրիպ", "բրազ", "բրատ", "բրետ", "բրեն", "բրեժ", "բրիտ", "բրյ", "բրոն", "բրոկ", "բրուտ", "բրուց", "բրուն", "բրահմ",
    "տրիպ", "տրիբ", "տրոմ", "տրոլ", "տրոց", "տրոպ", "տրան", "տրայ", "տրակ", "տրապ", "տրավ", "տրեն", "տրամվ", "տրիլ", "տրիո", "տրուս", "քրոմ", "քրիստ", "խրուշչ", "խրիմ", "խրիզ", "կլար", "կլիմ", "կլեր", "կլուբ", "կլաս", "կլին", "կլոն", "պլ", "բլոգ", "բլոկ", "պռո", "պռա",
    "սվ", "շվ", "քս", "սմոգ", "սմոլ", "սմար", "սմետ", "սլով", "սլավ", "սլայ", "սնուկ", "սնոբ", "վլադ", "քլոր", "քլին", "քվար", "քվազ", "տվեր", "գվին", "գվատ", "կվաս", "կվան", "թվիտ", "թվիթ", "թրեյ", "թրեն", "ղրիմ", "շլագ", "դնեստր", "փսիխ", "ցխինվ", "զմյ",
];

/// Native words with a schwa in the clusters that loans leave alone.
#[rustfmt::skip]
const NATIVE_STARTS: &[&str] = &["պրծ", "պրկ", "պրակ$", "պրաս", "պրպտ", "սվին$", "սվոր", "սվաղ", "քսան", "քսակ", "քսել", "քսուք", "պլոկ", "պլոճ", "պլուզ", "շվար", "շվաք"];

/// Words stressed before the last syllable: the number of full vowels from the stressed one to the end.
#[rustfmt::skip]
const EARLY_STRESS: &[(&str, usize)] = &[
    ("միթե", 2), ("դաժե", 2), ("գրեթե", 2), ("գոնե", 2), ("գուցե", 2), ("իհարկե", 2), ("որպեսզի", 2), ("երբևէ", 3), ("որևէ", 3), ("որևիցե", 4), ("նույնպես", 2), ("նույնիսկ", 2), ("արդյոք", 2), ("կարծես", 2), ("մանավանդ", 2), ("եվրո", 2), ("բրավո", 2),
    ("ուկրաինա", 2), ("ամերիկա", 3), ("աֆրիկա", 3), ("կորեա", 2), ("կուբա", 2), ("գվինեա", 2), ("օդեսա", 2), ("վարշավա", 2), ("վիեննա", 2), ("վենեսուելա", 2), ("սահարա", 2), ("ռուանդա", 2), ("ուգանդա", 2), ("ռիգա", 2), ("պրահա", 2), ("ճամայկա", 2), ("նիկարագուա", 3), ("մեքսիկա", 3),
    ("կանադա", 3), ("կոստառիկա", 2), ("գանա", 2), ("քենիա", 3), ("մարոկկո", 2), ("մոնակո", 3), ("մոնտենեգրո", 2), ("թբիլիսի", 2), ("վլադիմիր", 2), ("կոալա", 2), ("լոգիկա", 3), ("էկոնոմիկա", 3), ("ստատիստիկա", 3), ("կատաստրոֆա", 2), ("կորոնավիրուս", 3), ("նատօ", 2), ("հաիթի", 2),
    ("մալթա", 2), ("լիմա", 2), ("վիկիպեդիա", 3), ("ալյասկա", 2), ("հելսինկի", 3), ("տոկիո", 3), ("սարաևո", 3), ("բրազավիլ", 1),
];

/// Replace `root` wherever it stands in `w`, letter for letter.
fn respell(w: &mut Vec<char>, root: &str, by: &str) {
    let (start, end) = (root.starts_with('^'), root.ends_with('$'));
    let r: Vec<char> = root.chars().filter(|c| !matches!(c, '^' | '$')).collect();
    let by: Vec<char> = by.chars().collect();
    if r.len() > w.len() {
        return;
    }
    for i in 0..=w.len() - r.len() {
        if w[i..i + r.len()] == r[..] && !(start && i > 0) && !(end && i + r.len() != w.len()) {
            w[i..i + r.len()].copy_from_slice(&by);
        }
    }
}

/// Does the pattern (`^` start, `$` end) cover position `at` of the word?
fn covers(w: &[char], pat: &str, at: usize) -> bool {
    let (start, end) = (pat.starts_with('^'), pat.ends_with('$'));
    let r: Vec<char> = pat.chars().filter(|c| !matches!(c, '^' | '$')).collect();
    (at.saturating_sub(r.len() - 1)..=at).any(|i| w.len() >= i + r.len() && w[i..i + r.len()] == r[..] && !(start && i > 0) && !(end && i + r.len() != w.len()))
}

fn starts(w: &str, list: &[&str]) -> bool {
    list.iter().any(|p| p.strip_suffix('$').map_or(w.starts_with(p), |q| w == q))
}

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'ա' | 'ե' | 'է' | 'ը' | 'ի' | 'ո' | 'օ' | 'և' | 'œ')
}

const COPULA_NO_GLIDE: [&str; 4] = ["եմ", "ենք", "եք", "են"];

/// Sonority class of a consonant phone: r, l, nasal, v, ʀ, sibilant or fricative, plural kʰ, other stop.
fn class(p: &str) -> char {
    match p {
        "ɹ" | "r" => 'R',
        "l" => 'L',
        "n" | "m" => 'N',
        "v" => 'V',
        "ʀ" => 'G',
        "h" => 'H',
        "s" | "z" | "ʃ" | "ʒ" | "χ" | "f" => 'S',
        "kʰ" => 'K',
        _ => 'T',
    }
}

/// Where schwas go in a cluster: `true` at k puts one before consonant k. `start` and `end` say whether the cluster
/// touches the edge of the word, `article` that a final n is the article,
/// `west` that the word is Western.
fn schwas(c: &[&str], start: bool, end: bool, loan: bool, article: bool, west: bool) -> Vec<bool> {
    let n = c.len();
    let k: Vec<char> = c.iter().map(|p| class(p)).collect();
    let mut at = vec![false; n];
    let obstruent = |x: char| matches!(x, 'T' | 'S' | 'K' | 'G');
    let sibilant_stop = |i: usize| match c[i] {
        "s" => c.get(i + 1).is_some_and(|p| matches!(*p, "t" | "p" | "k" | "tʰ" | "pʰ" | "kʰ" | "tsʰ" | "b" | "d" | "ɡ")),
        "ʃ" => c.get(i + 1).is_some_and(|p| matches!(*p, "t" | "p" | "k" | "b" | "d" | "ɡ")),
        "z" => c.get(i + 1).is_some_and(|p| matches!(*p, "b" | "ɡ")),
        _ => false,
    };
    if start && !end {
        if n < 2 {
            return at;
        }
        // where the first syllable of the word begins: a sibilant and a stop are one onset
        let o = if sibilant_stop(0) && n == 2 {
            return at;
        } else if sibilant_stop(0) && (loan || matches!(k[2], 'V' | 'S') || n == 3 && k[2] == 'R' && matches!(c[1], "t" | "p" | "k" | "b" | "d" | "ɡ") || n > 3 && k[2] == 'R' && c[1] == "t") {
            if n == 3 && !matches!(k[2], 'V' | 'S') {
                return at;
            }
            1
        } else if loan && n == 2 && matches!(k[1], 'R' | 'L' | 'V' | 'S' | 'N') {
            return at;
        } else {
            0
        };
        // o . ə a (b): one consonant closes the syllable, or two when the second falls away
        at[o + 1] = true;
        let rest = &k[o + 1..];
        match rest.len() {
            0..=2 => {}
            _ => {
                let falling = matches!(rest[0], 'R' | 'L' | 'N') && obstruent(rest[1]);
                let closes = matches!(rest[1], 'R' | 'L' | 'N') && obstruent(rest[2]) || rest[1] == 'S' && rest[2] == 'T';
                if closes {
                    at[o + 2] = true;
                } else if falling && (matches!(rest[2], 'N' | 'K' | 'T' | 'V' | 'S') || rest[2] == 'R' && rest[0] == 'N') {
                    // ɡərt.nak, χəntʰ.ɹel
                } else {
                    at[o + 3] = true;
                }
            }
        }
        return at;
    }
    for i in 1..n {
        let (a, b, next) = (k[i - 1], k[i], k.get(i + 1).copied());
        if at[i - 1] && i + 1 < n {
            continue;
        }
        let last = i + 1 == n;
        if !last {
            // a sonorant between consonants is the nucleus: a-kən-ka-likʰ, ʒama-naka-ʃər-dʒan
            let liquid = matches!(b, 'R' | 'L');
            let nasal = b == 'N' && (next.is_some_and(|x| matches!(x, 'T' | 'S' | 'G') || x == 'K' && i + 2 < n || x == 'N' && c[i] == "n" && a == 'K') && a != 'N');
            let doubled = c[i - 1] == "n" && c[i] == "n";
            if b == 'N' && ((a == 'V' || doubled) && next.is_some_and(obstruent) || a == 'T' && next == Some('N')) || b == 'H' && matches!(next, Some('N') | Some('R')) {
                at[i + 1] = true;
            } else if liquid && a != 'L' || nasal {
                at[i] = true;
            } else if b == 'N' && next == Some('V') && (obstruent(a) || a == 'R') {
                at[i + 1] = true;
            } else if c[i - 1] == "ʒ" && c[i] == "ʃ" && next == Some('T') {
                at[i] = true;
            } else if b == 'S' && next == Some('T') && i >= 2 && matches!(k[i - 2], 'N' | 'R') && obstruent(a) && !end {
                at[i] = true;
            }
        } else if end {
            let (p, q) = (c[i - 1], c[i]);
            let ins = match b {
                'R' | 'L' | 'G' => !matches!(a, 'R') && !(a == 'L' && b == 'L') && !(p == q),
                'N' if q == "n" => !article && obstruent(a) || p == "m" || (p == "r" || p == "ɹ") && !article || a == 'V',
                'N' => p == "ʒ",
                _ if q == "d" => p == "tsʰ" || p == "s" && !west || p == "kʰ",
                _ if q == "s" => p == "tsʰ" || p == "v",
                _ => false,
            };
            at[i] = ins;
        }
    }
    at
}

pub fn word(lw: &str) -> String {
    read(lw, false)
}

/// Western Armenian (Beirut standard, as in Wiktionary's Western transcriptions): the two-way stop contrast.
pub fn word_western(lw: &str) -> String {
    read(lw, true)
}

/// The Western value of a stop or affricate letter: the voiced letters are voiceless aspirates and the plain ones voiced.
fn western(c: char) -> Option<&'static str> {
    Some(match c {
        'բ' => "pʰ",
        'գ' => "kʰ",
        'դ' => "tʰ",
        'ձ' => "tsʰ",
        'ջ' => "tʃʰ",
        'պ' => "b",
        'կ' => "ɡ",
        'տ' => "d",
        'ծ' => "dz",
        'ճ' => "dʒ",
        'ռ' => "ɹ",
        _ => return None,
    })
}

/// Reformed spellings with a real j at the start (classical եօթ, իւղ, իւր) and loans in յո-: everywhere else an initial յ is h.
#[rustfmt::skip]
const J_STARTS: &[&str] = &["յոթ", "յոգ", "յոդ", "յորղան", "յորուբ", "յուղ", "յուր", "յուան", "յուպիտ"];

/// Names and loans with u before a vowel, and the pronouns in -ու of compounds (այնուամենայնիւ).
#[rustfmt::skip]
const U_BEFORE_VOWEL: &[&str] = &[
    "այնու", "այսու", "լուանդ", "լուար", "մանագու", "նիկարագու", "նիքարակու", "նուակշոտ", "ռուանդ", "րուանտ", "ռուանտ", "վանուատ", "գուավա", "գուարանի", "կուավա", "կրուաս", "սեքսու", "սիտուաց", "մարիխու", "յուան", "հուան", "մենու", "նահու", "քուանշ", "անժու", "պուատ", "պուազ", "տասներկու", "երկու", "յագուար",
];

/// The classical spellings Western Armenian is written in, turned into the reformed ones: իւ (ʏ, or iv before a vowel and
/// at the end), եա, եօ (jo), էօ (œ), ոյ, յ- (h), final silent յ, օ, ւ for v, ու before a vowel for v. Sources: en.wikipedia "Classical Armenian
/// orthography" (յու- hu, եօթը jotʰə, Էօժենի œʒeni), krapar.org "Armenian Alphabet" (յ h in initial position, Աստուած asdvadz).
fn classical(src: &mut Vec<char>) {
    let s = std::mem::take(src);
    let n = s.len();
    let vowel = |c: Option<&char>| c.is_some_and(|&c| is_vowel_letter(c));
    let w: String = s.iter().collect();
    let kept = U_BEFORE_VOWEL.iter().find_map(|r| w.find(r).map(|b| w[..b].chars().count() + r.chars().count())).unwrap_or(0);
    // յուղարկաւորութիւն is no oil
    // (the classical spelling has իւ, եա for յու, յա after a consonant: a word with them is in the reformed one, Յուլյա)
    let reformed = s.get(1) == Some(&'ո') && s.windows(3).any(|t| !is_vowel_letter(t[0]) && t[1] == 'յ' && matches!(t[2], 'ո' | 'ա'));
    let j = reformed || J_STARTS.iter().any(|r| w.starts_with(r)) && !w.starts_with("յուղարկ");
    let mut i = 0;
    while i < n {
        match (s[i], s.get(i + 1)) {
            ('յ', _) if i == 0 && n > 1 && !j => src.push('հ'),
            ('ե', Some('օ')) => {
                src.extend(['յ', 'ո']);
                i += 1;
            }
            // (the name Լէօ has both vowels)
            ('է', Some('օ')) if !w.starts_with("լէօ") => {
                src.push('œ');
                i += 1;
            }
            // ծառայ, երեկոյ; a monosyllable and its compounds keep it (հայ, իրանահայ, գոյ)
            ('յ', None) if n > 3 && matches!(s[i - 1], 'ա' | 'ո') && s[..i - 1].iter().any(|c| is_vowel_letter(*c)) && !matches!(s[i - 2], 'հ' | 'բ' | 'վ') => {}
            ('ի', Some('ւ')) if s.get(i + 2).is_some() && !vowel(s.get(i + 2)) => {
                src.extend(['յ', 'ո', 'ւ']);
                i += 1;
            }
            ('ի', Some('ւ')) => {
                src.extend(['ի', 'վ']);
                i += 1;
            }
            ('ե', Some('ա')) if i > 0 && !vowel(s.get(i - 1)) => src.push('յ'),
            // արուեստ arvest, ծնուիլ dzənvil
            // գրուած kʰəɹvadz, զինուոր zinvor, Աստուած asdvadz
            ('ո', Some('ւ'))
                if i > 0
                    && !vowel(s.get(i - 1))
                    && s[i - 1] != 'յ'
                    && (matches!(s.get(i + 2), Some('ե' | 'է' | 'ի')) || matches!(s.get(i + 2), Some('ա' | 'ո' | 'օ' | 'ը')) && s.get(i + 2..i + 4) != Some(&['ո', 'ւ']) && i >= kept) =>
            {
                src.push('վ');
                i += 1;
            }
            ('ո', Some('յ')) if s.get(i + 2).is_some() && !vowel(s.get(i + 2)) => {
                src.extend(['ո', 'ւ']);
            }
            ('ւ', _) if i > 0 && s[i - 1] != 'ո' => src.push('վ'),
            (c, _) => src.push(c),
        }
        i += 1;
    }
}

/// First members of compounds, with the linking ա.
#[rustfmt::skip]
const FIRST_MEMBERS: &[&str] = &["ամենա", "բազմա", "կիսա", "նորա", "մեծա", "միա", "հնա", "ինքնա", "բարձրա", "ցածրա", "երկարա", "լայնա", "արագա", "դժվարա", "բարդա", "հակա", "համա", "արտա", "ենթա"];

fn read(lw: &str, west: bool) -> String {
    let mut src: Vec<char> = lw.chars().flat_map(|c| c.to_lowercase()).filter(|&c| base(c).is_some() || c == 'և').collect();
    if west {
        classical(&mut src);
    }
    let w: String = src.iter().collect();
    // the ջ of the surname suffix -ջյան stay voiced
    let surname = w.ends_with("ջյան");
    let n = src.len();
    // դ ձ after ր
    let keep: Vec<bool> = (0..n).map(|i| VOICED_AFTER_R.iter().any(|r| covers(&src, r, i))).collect();
    for i in 1..n {
        if !west && src[i - 1] == 'ր' && !keep[i] {
            src[i] = match src[i] {
                'դ' => 'թ',
                'ձ' => 'ց',
                c => c,
            };
        }
    }
    // արբանյակ keeps its b (Wiktionary, Eastern Armenian [ɑɾbɑnˈjɑk]); արբել, արբունք do not
    for (root, by) in ASPIRATED.iter().filter(|(root, _)| !west && !(*root == "^արբ" && w.starts_with("արբան"))) {
        let was = src.clone();
        respell(&mut src, root, by);
        if surname {
            src[n - 4] = was[n - 4];
        }
    }
    let loan = starts(&w, LOAN_STARTS) || w.starts_with('ֆ') && !w.starts_with("ֆռ") || w.starts_with("պր");
    let loan = loan && !starts(&w, NATIVE_STARTS);
    // հ is silent after ր in the roots խորհուրդ, աշխարհ, շնորհ, խոնարհ, ճանապարհ
    let silent: Vec<bool> = (0..n).map(|i| src[i] == 'հ' && i > 0 && src[i - 1] == 'ր' && ["խորհր", "խորհու", "աշխարհ", "շնորհ", "խոնարհ", "ճանապարհ"].iter().any(|r| covers(&src, r, i))).collect();
    // phones, with the letter each comes from
    let mut ph: Vec<(&'static str, usize)> = vec![];
    // a letter with a voiceless value
    let voiceless = |c: char| if west { "բգդձջթքփցչսշխֆ".contains(c) } else { "պտկփթքծճցչսշխֆ".contains(c) };
    let mut i = 0;
    while i < n {
        let c = src[i];
        if silent[i] {
            i += 1;
            continue;
        }
        let prev_vowel = ph.last().is_some_and(|p| is_vowel(p.0));
        let next = src.get(i + 1).copied();
        if c == 'ո' && next == Some('ւ') {
            // Western յու after a consonant is one front vowel (-ություն utʰʏn)
            if west && ph.len() >= 2 && ph[ph.len() - 1].0 == "j" && !is_vowel(ph[ph.len() - 2].0) {
                ph.pop();
                ph.push(("ʏ", i));
            } else {
                ph.push(("u", i));
            }
            i += 2;
            continue;
        }
        if c == 'և' {
            // և is jev at the start of a word and after a vowel (նաև najˈev, այլև), ev after a consonant
            if ph.is_empty() || prev_vowel {
                ph.push(("j", i));
            }
            ph.push(("e", i));
            ph.push((if next.is_some_and(voiceless) && next != Some('ս') { "f" } else { "v" }, i));
            i += 1;
            continue;
        }
        let b = if west { western(c).or(base(c)) } else { base(c) }.unwrap_or("");
        let p = match c {
            // the copula forms and the pronoun ով begin with a plain vowel in espeak (ˈem, ˈekʰ, ˈov); ես stays jˈes there
            'ե' if ph.is_empty() && COPULA_NO_GLIDE.contains(&w.as_str()) => "e",
            'ո' if ph.is_empty() && (w == "ով" || w.starts_with("ովքեր")) => "o",
            'ե' if ph.is_empty() => {
                ph.push(("j", i));
                "e"
            }
            'ո' if ph.is_empty() => {
                ph.push(("v", i));
                "o"
            }
            // ի before a vowel: a glide after a consonant, i + glide in the first syllable; -իա stays two syllables
            // (nor do -իերեն, -իորեն and -իություն: բոսնիերեն bosnieɹˈen)
            // a second member keeps its je, vo after the linking vowel: ամենաերկար, ամենաորակյալ (Y. Avetisyan, YSU Bulletin, Philology 2016/3)
            'ե' | 'ո' if !west && i >= 3 && FIRST_MEMBERS.iter().any(|f| f.chars().count() == i && w.starts_with(f)) => {
                ph.push((if c == 'ե' { "j" } else { "v" }, i));
                if c == 'ե' { "e" } else { "o" }
            }
            'ի' if next.is_some_and(|c| is_vowel_letter(c) && c != 'ի')
                && !(i + 2 == n && next == Some('ա'))
                && !["երեն", "որեն", "ություն"].iter().any(|t| w.char_indices().nth(i + 1).is_some_and(|(b, _)| w[b..].starts_with(t))) =>
            {
                if ph.iter().any(|p| is_vowel(p.0)) && !prev_vowel {
                    "j"
                } else {
                    "i"
                }
            }
            'յ' if prev_vowel => "ɪ",
            // վ and ղ before a voiceless consonant (not in a final վս, which takes a schwa instead: հյուրովս)
            'վ' if prev_vowel && next.is_some_and(voiceless) && !(next == Some('ս') && i + 2 == n) => "f",
            'ղ' if next.is_some_and(voiceless) => "χ",
            'ր' if !next.is_some_and(|n| is_vowel_letter(n)) => "r",
            _ => b,
        };
        ph.push((p, i));
        i += 1;
    }
    // ղբ is χp in the roots աղբ, ողբ, եղբայր, աղբյուր
    // (Western keeps the old plain stop there, written b: jeχbˈaɪr)
    for root in ["աղբ", "ողբ", "եղբ"] {
        if let Some(at) = w.find(root) {
            let i = w[..at].chars().count();
            for p in ph.iter_mut() {
                if p.1 == i + 1 && p.0 == "ʀ" {
                    p.0 = "χ";
                } else if p.1 == i + 2 && p.0.starts_with(['b', 'p']) {
                    p.0 = if west { "b" } else { "p" };
                }
            }
        }
    }
    // Western: a voiced obstruent before a voiceless one is voiceless (պահակցութիւն, զգաստ)
    if west {
        for k in 0..ph.len().saturating_sub(1) {
            if !is_vowel(ph[k + 1].0) && ph[k + 1].0 != "j" && matches!(class(ph[k + 1].0), 'T' | 'S' | 'K') && !matches!(ph[k + 1].0, "b" | "d" | "ɡ" | "dz" | "dʒ" | "z" | "ʒ") {
                ph[k].0 = match ph[k].0 {
                    "b" => "p",
                    "d" => "t",
                    "ɡ" => "k",
                    "z" => "s",
                    "ʒ" => "ʃ",
                    p => p,
                };
            }
        }
    }
    // schwas, cluster by cluster; the article -ն after a consonant is said with the next word and gets none (դաշտերն)
    let article = ["րն", "ստն", "շտն", "խտն", "ղտն", "րտն", "րդն"].iter().any(|e| w.ends_with(e));
    let mut out: Vec<(&str, bool)> = vec![]; // phone, inserted schwa
    let mut k = 0;
    while k < ph.len() {
        if is_vowel(ph[k].0) {
            out.push((ph[k].0, false));
            k += 1;
            continue;
        }
        let mut e = k;
        while e < ph.len() && !is_vowel(ph[e].0) {
            e += 1;
        }
        // a glide after the last consonant belongs to it
        let glide = e < ph.len() && e - k > 1 && ph[e - 1].0 == "j";
        let end = e - glide as usize;
        let cl: Vec<&str> = ph[k..end].iter().map(|p| p.0).collect();
        let mut at = schwas(&cl, k == 0, e == ph.len(), loan, article, west);
        if k > 0 && e < ph.len() {
            for j in 0..cl.len() {
                let i = ph[k + j].1;
                // a compound after its linking vowel, with at least two letters before that
                let here: String = src[i..].iter().collect();
                if j == 0 && i >= 3 && cl.len() >= 2 && matches!(src[i - 1], 'ա' | 'ե' | 'ո' | 'ի') && starts(&here, SCHWA_ROOTS) {
                    at[1] = true;
                }
            }
        }
        // the Western causative -ցնել has its own schwa: hakʰtsʰənˈel
        if west && k > 0 && e < ph.len() && cl.len() >= 2 && cl.ends_with(&["tsʰ", "n"]) {
            at.fill(false);
            at[cl.len() - 1] = true;
        }
        for (j, p) in cl.iter().enumerate() {
            if at[j] {
                out.push(("ə", true));
            }
            out.push((p, false));
        }
        if glide {
            out.push(("j", false));
        }
        k = e;
    }
    // letters without a vowel are read one by one: ՀՀ həhˈə
    if !out.is_empty() && !ph.iter().any(|p| is_vowel(p.0)) {
        let n = ph.len();
        return ph.iter().enumerate().map(|(i, p)| format!("{}{}ə", p.0, if i + 1 == n { "ˈ" } else { "" })).collect();
    }
    // stress: full vowels only, ə when there is no other
    let nucleus = |p: &str| is_vowel(p) && p != "ɪ" && p != "ə";
    let n_syl = out.iter().filter(|p| nucleus(p.0)).count();
    let from_end = if let Some(&(_, k)) = EARLY_STRESS.iter().find(|(e, _)| *e == w) {
        k
    } else if w.ends_with("իա") && n_syl >= 3 {
        3
    } else if ["երորդ", "երորդը", "երորդն"].iter().any(|e| w.ends_with(e)) && n_syl >= 3 {
        3
    } else {
        1
    };
    let stressed = (n_syl + 1).saturating_sub(from_end.min(n_syl.max(1)));
    let mut s = String::new();
    let mut syl = 0;
    let mut marked = false;
    for (p, _) in &out {
        if nucleus(p) {
            syl += 1;
            if syl == stressed {
                s.push('ˈ');
            } else if syl % 2 == 1 && syl + 1 < stressed {
                s.push('ˌ');
            }
        } else if *p == "ə" && n_syl == 0 && !marked {
            s.push('ˈ');
            marked = true;
        }
        s.push_str(p);
    }
    s
}

pub fn join(_outs: &mut [Out]) {}

const ONES: [&str; 10] = ["զրո", "մեկ", "երկու", "երեք", "չորս", "հինգ", "վեց", "յոթ", "ութ", "ինը"];
const TENS: [&str; 10] = ["", "տասն", "քսան", "երեսուն", "քառասուն", "հիսուն", "վաթսուն", "յոթանասուն", "ութսուն", "իննսուն"];

fn below_100(n: u128) -> String {
    let (t, u) = ((n / 10) as usize, (n % 10) as usize);
    match (t, u) {
        (0, u) => ONES[u].into(),
        (1, 0) => "տասը".into(),
        (t, 0) => TENS[t].into(),
        (t, u) => format!("{}{}", TENS[t], ONES[u]),
    }
}

fn below_1000(n: u128, out: &mut Vec<String>) {
    let (h, r) = ((n / 100) as usize, n % 100);
    if h > 0 {
        if h > 1 {
            out.push(ONES[h].into());
        }
        out.push("հարյուր".into());
    }
    if r > 0 {
        out.push(below_100(r));
    }
}

pub fn cardinal(n: u128) -> Vec<String> {
    if n == 0 {
        return vec!["զրո".into()];
    }
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d as usize - '0' as usize].to_string()).collect();
    }
    let mut out = vec![];
    for (v, name) in [(n / 1_000_000_000, "միլիարդ"), ((n / 1_000_000) % 1000, "միլիոն"), ((n / 1000) % 1000, "հազար")] {
        if v > 0 {
            if !(name == "հազար" && v == 1) {
                below_1000(v, &mut out);
            }
            out.push(name.into());
        }
    }
    if n % 1000 > 0 {
        below_1000(n % 1000, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "տոկոս",
        '$' => "դոլար",
        '€' => "եվրո",
        '£' => "ֆունտ",
        '&' => "և",
        '+' => "գումարած",
        '@' => "էթ",
        '°' => "աստիճան",
        '=' => "հավասար է",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{cardinal, word};

    #[test]
    fn western() {
        for (w, p) in [
            ("տուն", "dˈun"), ("պատ", "bˈad"), ("բառ", "pʰˈaɹ"), ("գիր", "kʰˈir"), ("ջուր", "tʃʰˈur"), ("կենդանի", "ɡˌentʰanˈi"),
            ("գրություն", "kʰəɹutʰˈʏn"), ("եղբայր", "jeχbˈaɪr"), ("հայ", "hˈaɪ"),
            // classical spelling
            ("լեզուն", "lezˈun"), ("արուեստ", "arvˈesd"), ("դիւրին", "tʰʏɹˈin"), ("երեկոյ", "jˌeɹeɡˈo"), ("յառաջ", "haɹˈatʃʰ"),
            ("յոյս", "hˈuɪs"), ("յունուար", "hunvˈar"), ("յուլիս", "hulˈis"), ("Յովհաննէս", "hˌovhannˈes"), ("յոթ", "jˈotʰ"), ("եօթը", "jˈotʰə"),
            ("Էօժէն", "œʒˈen"), ("Աստուած", "asdvˈadz"), ("գրուած", "kʰərvˈadz"), ("զինուոր", "zinvˈor"), ("թուական", "tʰəvaɡˈan"), ("Նիկարագուա", "nˌiɡaɹˈakʰua"), ("Յուլյա", "juljˈa"), ("Լէօ", "leˈo"),
        ] {
            assert_eq!(super::word_western(w), p, "{w}");
        }
    }

    #[test]
    fn letters_and_stress() {
        for (w, p) in [
            ("ես", "jˈes"),
            ("քեզ", "kʰˈez"),
            ("գիրք", "ɡˈirkʰ"),
            ("ջուր", "dʒˈur"),
            ("ձայն", "dzˈaɪn"),
            ("արև", "aɹˈev"),
            ("սիրում", "siɹˈum"),
            ("ստանալ", "stanˈal"),
            ("քնար", "kʰənˈar"),
            ("շնորհակալություն", "ʃənˌorakˌalutʰjˈun"),
            ("հայերեն", "hˌaɪeɹˈen"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn devoicing_and_syllabic_consonants() {
        for (w, p) in [
            ("բարձր", "bˈartsʰər"),
            ("երգչուհի", "jˌerkʰtʃʰuhˈi"),
            ("առաջին", "ˌaratʃʰˈin"),
            ("մեջ", "mˈetʃʰ"),
            ("նաև", "najˈev"),
            ("Մովսես", "mofsˈes"),
            ("ժողովրդական", "ʒˌoʀovərtʰakˈan"),
            ("ակնկալիք", "ˌakənkalˈikʰ"),
            ("խառն", "χˈarən"),
            ("ևս", "jˈevəs"),
        ] {
            assert_eq!(word(w), p, "{w}");
        }
    }

    #[test]
    fn numbers() {
        for (n, w) in [(0, "զրո"), (10, "տասը"), (11, "տասնմեկ"), (21, "քսանմեկ"), (100, "հարյուր"), (1000, "հազար"), (2024, "երկու հազար քսանչորս")] {
            assert_eq!(cardinal(n).join(" "), w, "{n}");
        }
    }
}

/// Units in the Western spelling: hyw.wikipedia writes քմ, մմ, սմ, քկ and քիլոմեթր, մեթր, քիլոկրամ.
const WESTERN_UNITS: &[(&str, &str)] =
    &[("քմ", "քիլոմեթր"), ("կմ", "քիլոմեթր"), ("մմ", "միլիմեթր"), ("սմ", "սանթիմեթր"), ("մ", "մեթր"), ("քկ", "քիլոկրամ"), ("կգ", "քիլոկրամ")];
/// Titles before a name: en.wiktionary պարոն (պրն.), the notices of the daily Aztag (Տիկ., Տոքթ., Պր.).
const WESTERN_TITLES: &[(&str, &str)] = &[("Պրն", "Պարոն"), ("պրն", "պարոն"), ("Պր", "Պարոն"), ("Տիկ", "Տիկին"), ("տիկ", "տիկին"), ("Տոքթ", "Տոքթոր"), ("տոքթ", "տոքթոր")];

/// Western Armenian: units after a number and titles before a name written out, before the passes all languages share.
pub(crate) fn western_text(text: &str) -> Option<String> {
    let c: Vec<char> = text.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\n');
    let word = |i: usize| -> String { c.get(i..).unwrap_or(&[]).iter().take_while(|c| c.is_alphabetic()).collect() };
    let dot = |i: usize| matches!(at(i), '.' | '\u{2024}');
    let mut out = String::with_capacity(text.len() + 16);
    let (mut i, mut changed) = (0, false);
    while i < c.len() {
        let start = i == 0 || !c[i - 1].is_alphabetic();
        let w = if start && c[i].is_alphabetic() { word(i) } else { String::new() };
        let n = w.chars().count();
        let mut b = i;
        while b > 0 && matches!(c[b - 1], ' ' | '\u{a0}') {
            b -= 1;
        }
        if n > 0 {
            // 5 քմ, 10 քմ², 20 քառ. քմ.; մ.թ. after a year is no metre
            let counted = i - b <= 1 && b > 0 && c[b - 1].is_ascii_digit();
            let square = counted && w == "քառ" && dot(i + 3);
            let u = if square { i + 4 + usize::from(at(i + 4) == ' ') } else { i };
            let symbol = if square { word(u) } else { w.clone() };
            if let Some((s, name)) = WESTERN_UNITS.iter().find(|(s, _)| counted && *s == symbol) {
                let mut e = u + s.chars().count();
                let power = matches!(at(e), '²' | '³').then(|| at(e));
                e += usize::from(power.is_some());
                let abbreviated = dot(e) && !(at(e + 1).is_alphabetic());
                if abbreviated || !dot(e) {
                    if i == b {
                        out.push(' ');
                    }
                    out.push_str(if square || power == Some('²') { "քառակուսի " } else if power.is_some() { "խորանարդ " } else { "" });
                    out.push_str(name);
                    // քմ-ը: քիլոմեթրը
                    let end = if at(e) == '-' { word(e + 1) } else { String::new() };
                    if (1..=3).contains(&end.chars().count()) {
                        out.push_str(&end);
                        e += 1 + end.chars().count();
                    } else if abbreviated {
                        // the period also ends the sentence
                        let last = (e + 1..c.len()).find(|&k| !c[k].is_whitespace()).is_none_or(|k| c[k].is_uppercase());
                        e += usize::from(!last);
                    }
                    i = e;
                    changed = true;
                    continue;
                }
            }
            if let Some((_, name)) = WESTERN_TITLES.iter().find(|(s, _)| *s == w && dot(i + n) && at(i + n + 1) == ' ' && at(i + n + 2).is_uppercase()) {
                out.push_str(name);
                i += n + 1;
                changed = true;
                continue;
            }
            out.push_str(&w);
            i += n;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    changed.then_some(out)
}

/// The numerals of Western Armenian where the Eastern spelling would be read with the wrong letters: միլիառ, զերօ (the others come out right).
pub fn cardinal_western(n: u128) -> Vec<String> {
    cardinal(n).into_iter().map(|w| match w.as_str() { "միլիարդ" => "միլիառ".into(), "զրո" => "զերօ".into(), _ => w }).collect()
}

/// The signs in the Western spelling (տոլար, եւրօ: hyw.wikipedia).
pub fn symbol_western(c: char) -> Option<&'static str> {
    match c {
        '$' => Some("տոլար"),
        '€' => Some("եւրօ"),
        _ => symbol(c),
    }
}

#[cfg(test)]
mod western_tests {
    #[test]
    fn units_titles_signs() {
        for (a, b) in [
            ("5 քմ եւ 10 քմ² եւ 20 քառ. քմ. է", "5 քիլոմեթր եւ 10 քառակուսի քիլոմեթր եւ 20 քառակուսի քիլոմեթր է"),
            ("3 կգ, 12.008 քմ-ը, 650 մ․", "3 քիլոկրամ, 12.008 քիլոմեթրը, 650 մեթր․"),
            ("Տոքթ. Յակոբ եւ Տիկ. Անի", "Տոքթոր Յակոբ եւ Տիկին Անի"),
        ] {
            assert_eq!(super::western_text(a).as_deref(), Some(b));
        }
        for t in ["100 մ.թ.", "Տիկ. եւ", "մ 5"] {
            assert_eq!(super::western_text(t), None, "{t}");
        }
        let p = |t: &str| crate::G2p::new(None).phonemize(t, crate::Lang::Hyw);
        assert_eq!(p("$5, €5, 0"), p("5 տոլար, 5 եւրօ, զերօ"));
        assert_eq!(p("12/03/2020"), p("12 Մարտ 2020"));
        assert_eq!(p("5 կմ"), "hˈinkʰ kʰˌilomˈetʰər");
    }
}

/// Armenian punctuation. The question mark ՞ and exclamation mark ՜ (and the emphasis mark ՛) are written over
/// the stressed vowel inside a word and split it in the tokenizer; they are removed there and the sentence they
/// mark ends in `?` / `!`. The full stop is ։ (U+0589), the comma ՝ (U+055D).
pub fn prenormalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending: Option<char> = None;
    for c in text.chars() {
        match c {
            '\u{055E}' => pending = Some('?'),
            '\u{055C}' => pending = Some('!'),
            '\u{055B}' => {}
            '\u{0589}' => {
                out.push(pending.take().unwrap_or('.'));
            }
            '\u{055D}' => out.push(','),
            '.' | '?' | '!' => {
                pending = None;
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    if let Some(p) = pending {
        out.push(p);
    }
    out
}
