//! Slovak grapheme-to-phoneme rules, notation shared with `cs.rs`.
//!
//! Slovak spelling is close to phonemic. Rules (Wikipedia, "Slovak phonology", and the
//! Wiktionary Slovak pronunciation appendix, both CC BY-SA, read 2026-11-28):
//! * stress is fixed on the first syllable ("Stress is fixed on the first syllable of a word");
//! * `ď ť ň ľ` are palatals `ɟ c ɲ ʎ`; plain `d t n l` are palatalised before `i í e` (and so before the
//!   `i` of `ia ie iu`) in native words; before long `é`, in hard adjective endings (`každej`, `krásneho`)
//!   and in every word that carries a loan morpheme or a non-native letter they stay hard (`loan`);
//! * `ia ie iu` are rising diphthongs (`ɪ̯` + vowel) in native words, `ô` is `u̯o`, `ä` is `æ`;
//!   `au eu ou` are the diphthongs `aʊ eʊ oʊ`;
//! * `r l` between consonants (or consonant and word end) are syllabic, `ŕ ĺ` their long forms;
//! * `ch` is `x`, `h` is written `h` as `cs.rs` writes it, `dz dž` are affricates;
//! * voicing assimilation (`vták` -> `ftaːk`) and final devoicing; sonorants do not trigger voicing,
//!   `v` takes the voicing of what follows but does not give it; in a syllable coda after a vowel it is
//!   the glide `u̯` (`rokov`, `pravda`, `dievča` `ɟɪ̯eʊtʃa`), unless a preposition or a prefix ends on that
//!   vowel (`pre všetky`, `avšak` `afʃak`, `návšteva`, `povstanie`);
//! * `-cia` loans (`polícia`, `generácia`) and `ten tento teda vtedy jeden` keep `d t n l` hard;
//! * `v` is written `v` except word-initially before a voiceless obstruent, where it is `f` (`vták`).
//! A monosyllabic preposition and the following word form one stress unit (`join`).

use crate::Out;

pub const IMPLEMENTED: bool = true;
pub const DECIMAL: &str = "celá";
pub const LETTERS: Option<&[&str; 26]> = Some(&[
    "aː", "beː", "tseː", "deː", "eː", "ef", "ɡeː", "haː", "iː", "jeː", "kaː", "el", "em", "en", "oː", "peː", "kveː",
    "er", "es", "teː", "uː", "veː", "dvojiteːveː", "iks", "ipsilon", "zet",
]);

/// Monosyllabic prepositions that take the stress of the following word.
const PREPS: &[&str] = &[
    "na", "do", "po", "od", "pre", "pri", "za", "nad", "pod", "bez", "cez", "u", "o", "v", "k", "s", "z", "so", "zo", "ku",
    "vo", "pred", "medzi", "okolo", "popri", "podľa", "kvôli",
];

/// Clitics and function words read without a stress mark (the published sample passage writes
/// `sa`, `a`, `je`, `z` unstressed).
const UNSTRESSED: &[&str] = &[
    "a", "i", "sa", "si", "je", "som", "sme", "ste", "sú", "by", "bol", "bola", "bolo", "boli", "mi", "ti", "ho", "mu",
    "ma", "ťa", "nás", "vás", "im", "ich", "že", "aj", "ani", "ale", "no", "či", "ak", "keď", "lebo", "ako", "som",
];

/// Morphemes of international (loan) vocabulary. A word that carries one keeps every `d t n l` hard
/// before `e i` (codified Slovak pronunciation: palatalisation holds in native words only; `politika`
/// `politika`, `študent` `ʃtudent`, `ministerstvo` `ministerstvo`). Suffixes are given with their case
/// forms; `^` / `$` anchor to the word start / end.
const LOAN: &[&str] = &[
    // (-itou -itom are left out: they are also the native adjectives in -itý, `dôležitou`)
    // -ita -atív/-itív/-ktív -zív -sív (not native navštíviť) -ent/-enc -ista -izmus/-izácia/-izovať -ifikovať -ický -álny/-iál -átor/-itor -graf -lóg
    "ita", "itu$", "itám", "ity$", "itov$", "it$", "atív", "itív", "ktív", "zív", "sív", "ent", "enc", "ista", "istick",
    "izm", "izá", "izov", "ifik", "ick", "áln", "iál", "ator", "itor", "graf", "lóg",
    // -ite of nouns, with a vowel before it (kvalite; the imperatives chcite, rite are native)
    "alite$", "elite$", "ilite$", "zite$", "acite$", "ivite$", "arite$", "orite$", "unite$",
    "oliv", "alibi", "triolet", "proletar", "kristián",
    // theo- tele- inter- anti- mini- elektr-, -ium -dio
    "teo", "teó", "^telev", "^telef", "^teleg", "^telek", "inter", "^anti", "^mini", "elektr", "ium", "dio", "diu",
    // -ter of loan nouns (minister, charakter, liter) and its derivatives (ministerka, ministerstvo)
    "ter$", "teru$", "terom$", "terov$", "terk", "terstv",
    // vowel sequences native words do not have
    "ié", "ió",
    // frequent loans and names without such a mark
    "medic", "medit", "médi", "^medi", "^model", "model$", "modern", "^video", "^videá", "^videa", "^videu", "^videí", "^videj", "^test", "otest", "protest", "termín", "titul", "^temp", "motiv", "motív", "terap", "hotel", "motel", "detail", "^diam", "^diag",
    "^dialó", "^dialek", "^dekád", "^depres", "^demo", "^degrad", "^dividend", "^ideá", "^idea", "^ideol", "^indi", "liter", "archite", "septemb", "decemb", "^tím", "terén", "^tenis", "stereot",
    "aktiv", "autenti", "investi", "tradič", "tradíc", "kritiz", "kritic", "politi", "tendenc", "inštit", "inštin", "stimul", "katedr", "charakter", "koordin", "pesticíd", "palestín", "latin", "tender",
    "satelit", "parti", "partner", "teror", "martin", "terez", "teréz", "teras", "^tech", "intel", "adekvát", "cholester", "amsterd", "štatist", "mantinel", "akadem", "bordel", "penis", "nerv", "negat", "negác", "univerz",
    "kabinet", "klarinet", "bajonet", "sonet", "marionet", "^kornet", "planet", "palet", "tablet", "toalet", "balet", "etiket", "kvintet", "kvartet", "omelet", "kadet", "^apet", "sakrist", "salmonel", "^tunel", "^panel", "^kolonel",
    "mortadel", "^dezer", "^dek", "^debat", "^debut", "^demis", "^deriv", "^deton", "^destil", "^tenor", "^tenz",
    "atičk", "^amnest", "^vestib", "^telúr", "^tiráž", "átor", "artikul", "artrit", "^deminut", "determin", "kultiv", "luterán", "substant", "^stípl", "^diva$", "^líd", "krokod", "orchid",
    "diakon", "radiát", "^preced", "aldehyd", "bidet", "^idey$", "anekdot", "brunet", "negli", "neptún", "aristot", "heteron", "pederast", "presbyt",
    "inzulín", "miliard", "epileps", "trolejb", "amplitúd", "adolesc", "komplic", "celiak", "leveller", "^spojler", "^lesb", "^helen", "^elen", "^alen", "^leopold", "jeruzal", "^dezider",
    "^audi", "komunik", "minút", "minim", "^adel", "biden", "^diet", "tetov", "^diana$", "^denis$", "^tibor", "^kristín", "^tréner", "^atlant", "^system", "^titán", "^únie$", "^nikel$",
];

#[derive(Clone, Copy, PartialEq)]
enum K {
    V,
    Son,
    Obs,
}

#[derive(Clone)]
struct Seg {
    ph: &'static str,
    k: K,
    /// a preposition or a prefix ends right before this segment (`pre|všetky`, `po|vstanie`)
    joint: bool,
}

fn s(ph: &'static str, k: K) -> Seg {
    Seg { ph, k, joint: false }
}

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

fn is_voiced(p: &str) -> bool {
    !voiceless_of(p).is_empty() && p != "v"
}

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'á' | 'ä' | 'e' | 'é' | 'i' | 'í' | 'o' | 'ó' | 'ô' | 'u' | 'ú' | 'y' | 'ý' | 'ö' | 'ő' | 'ü' | 'ű')
}

fn covered(c: &[char], i: usize, stems: &[&str]) -> bool {
    // `^` and `$` in a stem anchor it to the start / end of the word
    // a word glued to its preposition (`v|tejto`) starts after the `|`
    let w: String = std::iter::once('^').chain(c.iter().map(|&x| if x == '|' { '^' } else { x })).chain(std::iter::once('$')).collect();
    let i = i + 1;
    for st in stems {
        let n = st.chars().count();
        let mut from = 0;
        while let Some(p) = w[from..].find(st) {
            let start = w[..from + p].chars().count();
            if start <= i && i < start + n {
                return true;
            }
            from += p + st.len().max(1);
            if from >= w.len() {
                break;
            }
        }
    }
    false
}

/// Native words with hard `d t n` before `e`: the demonstratives `ten tento tej tejto teda vtedy` and the
/// numeral `jeden jedenásť`, `tí tie teraz žiaden` (all hard in the Wiktionary pronunciations; `tenký`, `jedenie` stay soft).
const HARD_WORDS: &[&str] = &[
    "^ten$", "^tent", "^tej", "^ted", "^vted", "^jeden$", "ťjeden$", "iatjeden$", "^jedenás", "^jedenadva", "^jedenk", "^tie$", "^tiet", "^tí$", "^tít", "teraz$", "terajš", "žiaden$", "žiadne$", "^piate$", "^onen$", "^tamt", "^inej$", "^onej$", "vtedy$", "^iní$", "^mladí$",
    // the prefix od- pred- before a vowel: odísť, odišiel, predíde
    "^odíd", "^odís", "^odíď", "^odiš", "^predíd", "^predís", "^predíď", "^predišl", "^nadíd", "^nadís", "^nadíď", "^nadiš", "^podíd", "^podís", "^podíď", "^podišiel", "^podišl",
];

fn short_vowel(c: char) -> bool {
    matches!(c, 'a' | 'ä' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// The letters of the word part that holds `c[i]` (a word glued to its preposition is `v|tejto`).
fn part(c: &[char], i: usize) -> &[char] {
    let a = c[..i].iter().rposition(|&x| x == '|').map_or(0, |p| p + 1);
    let b = c[i..].iter().position(|&x| x == '|').map_or(c.len(), |p| i + p);
    &c[a..b]
}

/// A loan word: a loan morpheme (`LOAN`), a letter native Slovak does not have (`f g x q w ó`: Slovak `h` is
/// the reflex of Slavic g, and f only enters with loans), a `-ika`/`-ik` stem after a short syllable (native
/// `-ík` shortens to `-ik` only after a long one, `kútik`), a `-Xia` loan noun, or a `di-` + consonant start
/// (native `di-` words are the `div-` family).
fn loan(w: &[char]) -> bool {
    let n = w.len();
    let s: String = w.iter().collect();
    if loan_ne(w) {
        return true;
    }
    // native words with g: grúň, gazda, miagať
    let g = !["grún", "gazd", "gajd", "miag", "strig", "cengá"].iter().any(|x| s.contains(x));
    if s.chars().any(|c| matches!(c, 'f' | 'x' | 'q' | 'w' | 'ó' | 'ö' | 'ü') || c == 'g' && g) || cia_loan(w) {
        return true;
    }
    let anchored = format!("^{s}$");
    if s.starts_with("podnik") || s.starts_with("dievčen") {
        return false;
    }
    if LOAN.iter().any(|m| anchored.contains(m)) || (anchored.contains("ektor") && !anchored.contains("iektor")) {
        return true;
    }
    if n >= 3 && w[0] == 'd' && w[1] == 'i' && !is_vowel_letter(w[2]) && w[2] != 'v' {
        return true;
    }
    // -ik / -ika (and case forms) after a short-vowel syllable: Atlantik, kritika, klinika, technika
    for k in 2..n.saturating_sub(1) {
        if w[k] == 'i' && w[k + 1] == 'k' {
            let rest: String = w[k + 2..].iter().collect();
            if !["", "a", "y", "e", "u", "ou", "ám", "ách", "ami", "om", "ov", "ovi", "i"].contains(&rest.as_str()) {
                continue;
            }
            if let Some(v) = w[..k - 1].iter().rposition(|&x| is_vowel_letter(x)) {
                // (ia is long: snehuliačik)
                if short_vowel(w[v]) && !is_vowel_letter(w[k - 1]) && !(v > 0 && w[v - 1] == 'i' && w[v] == 'a') {
                    return true;
                }
            }
        }
    }
    false
}

/// neo- and neu- of loans (neón, neoklasický, neutrálny, neuróza), not the negative ne- (neobyčajný, neurobil).
fn loan_ne(w: &[char]) -> bool {
    let s: String = w.iter().collect();
    ["neon", "neón", "neokl", "neoli", "neofa", "neogo", "neoko", "neobar", "neodým", "neolog", "neorea", "neopr", "neutr", "neutó", "neuró", "neurol", "neurot", "neurove", "neurova", "neurop", "neurochi", "neurobio", "neural", "neurál", "neurast", "neurit", "neumann"].iter().any(|x| s.starts_with(x)) && !s.starts_with("neopra")
}

/// `d t n l` + an adjective case ending of the hard declension (`-ej -eho -emu`, `každej`, `krásneho`,
/// `zelenej`): hard, as in `-ý -ého -ému`. Short pronouns (`nej neho nemu`) are soft; `-ádej` is the noun `nádej`.
fn adj_ending(w: &[char], i: usize) -> bool {
    let s: String = w.iter().collect();
    let n = w.len();
    (n >= 5 && i + 3 == n && s.ends_with("ej") && !["ádej", "menej", "matej", "zlodej", "ďalej"].iter().any(|e| s.ends_with(e)))
        // the plural of persons, schopní ostatní; not dní, sní, plní, verbs (umožní) and nouns (úrovní)
        || (n >= 5 && i + 2 == n && s.ends_with("ní") && !is_vowel_letter(w[n - 3]) && !matches!(w[n - 3], 'd' | 'h' | 'l' | 'ĺ' | 'ŕ')
            && !["skutoční", "plyvní", "umožní", "emožní", "erejní", "častní", "uvoľní", "ozorní", "uplatní", "úrovní", "iesní", "ťovní", "arní"].iter().any(|e| s.ends_with(e)))
        || (n >= 6 && i + 4 == n && (s.ends_with("eho") || s.ends_with("emu")))
}

/// Loan nouns in `-ia` (all cases): `-cia -gia -fia` (`polícia`, `lekcia`, `existencia`: 112 of 112 such words in
/// the Wiktionary pronunciations are hard), and `-Xia` after a long vowel (`televízia`, `história`, `Itália`,
/// `melódia`, `akadémia`): the hiatus loan ending. Native `-ia` forms (`ľudia`, `nesia`, `vidia`) follow a short
/// syllable or another consonant.
fn cia_loan(c: &[char]) -> bool {
    let n = c.len();
    for e in ["ia", "ie", "ii", "iu", "iou", "ií", "iám", "iách", "iami"] {
        let m = e.chars().count();
        if n < m + 3 || !c.ends_with(&e.chars().collect::<Vec<_>>()) {
            continue;
        }
        let x = c[n - m - 1];
        if matches!(x, 'c' | 'g' | 'f') || (!is_vowel_letter(x) && matches!(c[n - m - 2], 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ý')) {
            return true;
        }
    }
    false
}

/// Prefixes that end in a vowel, and the onsets of the v-initial stems they attach to (`a|však`, `ná|všteva`,
/// `po|vstanie`, `predo|všetkým`, `do|vtedy`, `o|vplyvniť`). `vc vč` are left out: ovca, ovčí are one stem.
const V_PREFIXES: &[&str] = &["a", "do", "na", "ná", "nado", "naj", "ne", "nie", "o", "po", "pod", "podo", "pre", "pred", "predo",
    "pri", "prí", "u", "ú", "vy", "vý", "za", "zá", "zo", "so", "od", "odo", "ob", "obo", "roz", "rozo", "pa"];
const V_STEMS: &[&str] = &["vš", "vst", "vs", "vt", "vp", "vk", "vch"];

/// `c[i]` is a `v` that opens a word after its preposition (`pre|všetky`) or a stem after a prefix (`a|však`):
/// it takes the voicing of what follows like a word-initial v, even after a vowel.
fn v_after_joint(c: &[char], i: usize) -> bool {
    let start = c[..i].iter().rposition(|&x| x == '|').map_or(0, |p| p + 1);
    if i > 0 && c[i - 1] == '|' {
        return true;
    }
    let pre: String = c[start..i].iter().collect();
    let rest: String = c[i..].iter().collect();
    V_PREFIXES.contains(&pre.as_str()) && V_STEMS.iter().any(|st| rest.starts_with(st))
}

/// d t n l before a front vowel: soft in native words. The negative prefix `ne-` stays soft in a loan
/// (`neinteligentný`).
fn soft_here(c: &[char], i: usize) -> bool {
    if !matches!(c.get(i + 1), Some('i' | 'í' | 'e' | 'ä')) || covered(c, i, HARD_WORDS) {
        return false;
    }
    let a = c[..i].iter().rposition(|&x| x == '|').map_or(0, |p| p + 1);
    let w = part(c, i);
    let j = i - a;
    if j == 0 && c[i] == 'n' && c.get(i + 1) == Some(&'e') && !loan_ne(w) && !covered(w, 0, &["^nerv", "^negat", "^negác"]) {
        return true;
    }
    // the plural ending -i of persons is native and soft in loans too: študenti, turisti, partizáni (not martini, bikini)
    if w.len() >= 6 && j + 2 == w.len() && w[j + 1] == 'i' && matches!(w[j], 'd' | 't' | 'n') && !(w[j] == 'n' && w[j - 1] == 'i') {
        return true;
    }
    if native_ending(w, j) {
        return true;
    }
    !loan(w) && !adj_ending(w, j)
}

/// `d t n` of an ending that is native, and soft, in loan words too: verbs in `-jete -áte -íte` (`fotografujete`), the verbal
/// nouns in `-anie -enie` (`fungovanie`), adverbs and comparatives in `-ne -nejší` (`normálne`, `modernejší`), `-ník` (`závodník`), `-čtina -ština` (`angličtina`); and the name František.
fn native_ending(w: &[char], j: usize) -> bool {
    let (before, rest): (String, String) = (w[..j].iter().collect(), w[j..].iter().collect());
    let has = |b: &[&str], r: &[&str]| b.iter().any(|x| before.ends_with(x)) && r.contains(&rest.as_str());
    has(&["je", "á", "í"], &["te"])
        // the cases of loan nouns: balete, debate, tabletiek
        || has(&["e", "deba"], &["te"]) || has(&["e"], &["tiek"])
        || w.len() >= 6 && has(&["a", "e"], &["nie", "nia", "niu", "ním"])
        || rest.starts_with("ník")
        || (rest == "ne" || rest.starts_with("nejš")) && w.len() > 5 && j > 0 && w[j - 1..j].iter().all(|&x| is_cons_letter(x))
        || (before.ends_with('č') || before.ends_with('š')) && rest.starts_with("tin")
        || rest.starts_with("tiš") && before == "fran"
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
    if lw == "sme" {
        return "zme".into();
    }
    if let Some(r) = crate::loans::respell("sk", &lw) {
        return hard(&word(&r));
    }
    render(&segments(&c), !UNSTRESSED.contains(&lw.as_str()))
}

/// d t n l stay hard in the words of `loans`.
fn hard(ph: &str) -> String {
    ph.replace('ʎ', "l").replace('ɲ', "n").replace('ɟ', "d").replace('c', "t")
}

/// Letters of two words glued with a `|` boundary (blocks palatalisation, syllabic and glide rules).
fn glued(a: &str, b: &str) -> String {
    let c: Vec<char> = format!("{a}|{b}").chars().filter(|c| c.is_alphabetic() || *c == '|').collect();
    render(&segments(&c), true)
}

fn is_cons_letter(c: char) -> bool {
    c.is_alphabetic() && !is_vowel_letter(c)
}

/// `i` + vowel read as two syllables (hiatus) rather than a rising diphthong: loan endings
/// -cia -fia -gia -zia -mia, -ium/-ius, and -ria -lia -nia -nie after a stressed long vowel.
fn hiatus(c: &[char], i: usize) -> bool {
    let n = c.len();
    let end = i + 2 == n; // `i` + vowel closes the word
    let pre = c[i - 1];
    let v = c[i + 1];
    if v == 'u' {
        return i + 3 == n && matches!(c.get(i + 2), Some('m' | 's'));
    }
    if v == 'a' && end && matches!(pre, 'c' | 'f' | 'g' | 'z' | 'm') {
        return true;
    }
    if end && matches!(pre, 'l' | 'r' | 'n' | 'd' | 's') && (v == 'a' || (v == 'e' && pre == 'n')) {
        return i >= 2 && matches!(c[i - 2], 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ý');
    }
    false
}

fn segments(c: &[char]) -> Vec<Seg> {
    let mut out: Vec<Seg> = Vec::new();
    let n = c.len();
    let mut i = 0;
    let prev_vowel = |out: &Vec<Seg>| out.last().is_some_and(|x| x.k == K::V);
    while i < n {
        let ch = c[i];
        let nx = c.get(i + 1).copied();
        let long = |short: &'static str, lng: &'static str, is_long: bool| if is_long { lng } else { short };
        match ch {
            '|' => {}
            'a' | 'á' => out.push(s(long("a", "aː", ch == 'á'), K::V)),
            'ä' => out.push(s("æ", K::V)),
            // röntgenovať, angström, jüan with e and i in the Wiktionary development words (others there keep ø y)
            'ö' | 'ő' => out.push(s("e", K::V)),
            'ü' | 'ű' => out.push(s("i", K::V)),
            'e' | 'é' => out.push(s(long("e", "eː", ch == 'é'), K::V)),
            'i' | 'í' | 'y' | 'ý' => {
                let is_long = matches!(ch, 'í' | 'ý');
                // ia ie iu after a consonant: rising diphthong
                let after_cons = i > 0 && is_cons_letter(c[i - 1]);
                if ch == 'i' && after_cons && matches!(nx, Some('a' | 'e' | 'u')) && !hiatus(c, i) {
                    out.push(s("ɪ̯", K::Son));
                } else {
                    out.push(s(long("i", "iː", is_long), K::V));
                }
            }
            'o' | 'ó' => {
                if ch == 'o' && nx == Some('u') {
                    out.push(s("oʊ", K::V));
                    i += 1;
                } else {
                    out.push(s(long("o", "oː", ch == 'ó'), K::V));
                }
            }
            'ô' => {
                out.push(s("u̯", K::Son));
                out.push(s("o", K::V));
            }
            'u' | 'ú' => out.push(s(long("u", "uː", ch == 'ú'), K::V)),
            'b' => out.push(s("b", K::Obs)),
            'c' => out.push(s("ts", K::Obs)),
            'č' => out.push(s("tʃ", K::Obs)),
            'd' => {
                if nx == Some('z') {
                    out.push(s("dz", K::Obs));
                    i += 1;
                } else if nx == Some('ž') {
                    out.push(s("dʒ", K::Obs));
                    i += 1;
                } else if soft_here(c, i) {
                    out.push(s("ɟ", K::Obs));
                } else {
                    out.push(s("d", K::Obs));
                }
            }
            // keďže, buďže
            'ď' if nx == Some('ž') => {
                out.push(s("ʤ", K::Obs));
                i += 1;
            }
            'ď' => out.push(s("ɟ", K::Obs)),
            'f' => out.push(s("f", K::Obs)),
            'g' => out.push(s("ɡ", K::Obs)),
            // Tóth, Horváth, theta (by the Wiktionary development words)
            'h' if i > 0 && matches!(c[i - 1], 't' | 'g') => {}
            'h' => out.push(s("h", K::Obs)),
            'j' => out.push(s("j", K::Son)),
            'k' => out.push(s("k", K::Obs)),
            'l' | 'ĺ' | 'r' | 'ŕ' => {
                let liquid = if matches!(ch, 'l' | 'ĺ') { "l" } else { "r" };
                let syl = {
                    let prev_c = i == 0 || (is_cons_letter(c[i - 1]) && c[i - 1] != '|') || (c[i - 1] == '|' && false);
                    let next_ok = match nx {
                        None => true,
                        Some(x) => !is_vowel_letter(x) && x != '|' && !matches!(x, 'ĺ' | 'ŕ'),
                    };
                    matches!(ch, 'ĺ' | 'ŕ') || (prev_c && next_ok && !(i == 0 && nx.is_none()))
                };
                if matches!(ch, 'ĺ' | 'ŕ') {
                    out.push(s(if liquid == "l" { "l̩ː" } else { "r̩ː" }, K::V));
                } else if syl && !prev_vowel(&out) {
                    out.push(s(if liquid == "l" { "l̩" } else { "r̩" }, K::V));
                } else if liquid == "l" && soft_here(c, i) {
                    out.push(s("ʎ", K::Son));
                } else {
                    out.push(s(liquid, K::Son));
                }
            }
            'ľ' => out.push(s("ʎ", K::Son)),
            'm' => out.push(s("m", K::Son)),
            'n' => {
                if soft_here(c, i) {
                    out.push(s("ɲ", K::Son));
                } else if matches!(nx, Some('k' | 'g')) {
                    out.push(s("ŋ", K::Son));
                } else {
                    out.push(s("n", K::Son));
                }
            }
            'ň' => out.push(s("ɲ", K::Son)),
            'p' => out.push(s("p", K::Obs)),
            'q' => {
                out.push(s("k", K::Obs));
                out.push(s("v", K::Obs));
            }
            // sh of foreign names (Kinshasa); native Slovak writes zh
            's' if nx == Some('h') => {
                out.push(s("ʃ", K::Obs));
                i += 1;
            }
            's' => out.push(s("s", K::Obs)),
            'š' => out.push(s("ʃ", K::Obs)),
            't' => {
                if soft_here(c, i) {
                    out.push(s("c", K::Obs));
                } else {
                    out.push(s("t", K::Obs));
                }
            }
            'ť' => out.push(s("c", K::Obs)),
            'v' | 'w' => out.push(Seg { joint: v_after_joint(c, i), ..s("v", K::Obs) }),
            // exil, existencia, exorcizmus (by the Wiktionary development words)
            'x' if i > 0 && c[i - 1] == 'e' && (i == 1 || i == 3 && c.starts_with(&['n', 'e'])) && nx.is_some_and(is_vowel_letter) => {
                out.push(s("ɡ", K::Obs));
                out.push(s("z", K::Obs));
            }
            'x' => {
                out.push(s("k", K::Obs));
                out.push(s("s", K::Obs));
            }
            'z' => out.push(s("z", K::Obs)),
            'ž' => out.push(s("ʒ", K::Obs)),
            _ => {}
        }
        // ch digraph handled when we see 'c' followed by 'h'
        if ch == 'c' && nx == Some('h') {
            out.pop();
            out.push(s("x", K::Obs));
            i += 1;
        }
        i += 1;
    }
    // au eu: u after a vowel is the glide of a diphthong, not across the negative ne- (neurobil)
    let mut j = if c.starts_with(&['n', 'e', 'u']) && !loan_ne(c) { 2 } else { 0 };
    while j + 1 < out.len() {
        if out[j].k == K::V && out[j].ph.len() == 1 && matches!(out[j].ph, "a" | "e") && out[j + 1].ph == "u" {
            // only when spelled au/eu with u short: keep the vowel and add the glide
            out[j].ph = if out[j].ph == "a" { "aʊ" } else { "eʊ" };
            out.remove(j + 1);
        }
        j += 1;
    }
    assimilate(&mut out);
    out
}

fn assimilate(segs: &mut Vec<Seg>) {
    let n = segs.len();
    // Afganistan: f before a voiced obstruent is v, never the glide of a written v
    for g in segs.iter_mut().filter(|g| g.ph == "f") {
        g.joint = true;
    }
    // regressive voicing, right to left; word-final obstruents devoice
    for i in (0..n).rev() {
        if segs[i].k != K::Obs {
            continue;
        }
        let ph = segs[i].ph;
        let next_obs = segs.get(i + 1).filter(|x| x.k == K::Obs).map(|x| x.ph);
        match next_obs {
            Some(nx) if nx != "v" || true => {
                if nx == "v" && ph != "v" {
                    // v does not trigger voicing, but a voiceless/voiced pair before it stays as spelled
                    continue;
                }
                if is_voiced(nx) {
                    let v = voiced_of(ph);
                    if !v.is_empty() {
                        segs[i].ph = v;
                    }
                } else if nx != "v" {
                    // after a vowel v keeps its voicing before a voiceless obstruent (dievča ɟɪ̯evtʃa, ovca, najnovší:
                    // 198 such words in the Wiktionary pronunciations write v, 14 u̯ and 6 f)
                    // (a syllabic r̩ l̩ is not a vowel here: prvky keeps f; nor is the vowel of a preposition or prefix:
                    // pre všetky, avšak, návšteva, povstanie take f)
                    let after_vowel = i > 0 && segs[i - 1].k == K::V && !segs[i - 1].ph.starts_with(['r', 'l']) && !segs[i].joint;
                    let v = if ph == "v" && after_vowel { "" } else { voiceless_of(ph) };
                    if !v.is_empty() {
                        segs[i].ph = v;
                    }
                } else {
                    // before v
                }
            }
            _ => {
                if i + 1 == n {
                    let v = voiceless_of(ph);
                    if !v.is_empty() && ph != "v" {
                        segs[i].ph = v;
                    }
                } else if ph == "v" {
                    // v before a voiceless obstruent is f handled below; before sonorant/vowel it stays
                }
            }
        }
    }
    // a stop before the affricate of the same place merges into it (dcéra, srdce: one ts)
    let mut j = 0;
    while j + 1 < segs.len() {
        if matches!(segs[j].ph, "t" | "d") && matches!(segs[j + 1].ph, "ts" | "tʃ" | "dz" | "dʒ") {
            segs[j].ph = "";
        }
        j += 1;
    }
    // word-initial v before a voiceless obstruent -> f (vták, vkus); elsewhere v stays v
    if n >= 2 && segs[0].ph == "v" && segs[1].k == K::Obs && !is_voiced(segs[1].ph) && segs[1].ph != "v" {
        segs[0].ph = "f";
    }
    // v closing a syllable after a vowel is the glide u̯ (codified Slovak: `rokov` `rokou̯`, `pravda` `prau̯da`,
    // `slávny` `slaːu̯ni`, `dievča`): at word end or before an obstruent or a nasal; before `r l j` it opens
    // the next syllable (`ovládať`). After a short a e o it is the same diphthong as spelled `au eu ou`.
    // A v that starts a stem after a prefix (`avšak`) is not in a coda. After a consonant a final v is f (`krv`).
    let mut j = 1;
    while j < segs.len() {
        let next_ok = segs.get(j + 1).map_or(true, |x| x.k == K::Obs || matches!(x.ph, "m" | "n" | "ɲ" | "ŋ"));
        if segs[j].ph == "v" && !segs[j].joint && next_ok {
            let pv = segs[j - 1].ph;
            if segs[j - 1].k == K::V && !pv.starts_with(['r', 'l']) {
                match pv {
                    "a" | "e" | "o" => {
                        segs[j - 1].ph = match pv { "a" => "aʊ", "e" => "eʊ", _ => "oʊ" };
                        segs.remove(j);
                        continue;
                    }
                    _ => segs[j] = s("u̯", K::Son),
                }
            } else if j + 1 == segs.len() {
                segs[j].ph = "f";
            }
        }
        j += 1;
    }
}

fn render(segs: &[Seg], stressed: bool) -> String {
    let mut out = String::with_capacity(segs.len() * 2);
    let mut done = !stressed;
    for (i, sg) in segs.iter().enumerate() {
        // stress goes before the first nucleus; a rising glide belongs to its vowel
        let is_glide = matches!(sg.ph, "ɪ̯" | "u̯") && segs.get(i + 1).is_some_and(|x| x.k == K::V);
        if !done && (sg.k == K::V || is_glide) {
            out.push('ˈ');
            done = true;
        }
        out.push_str(sg.ph);
    }
    out
}

fn first_phone(p: &str) -> &str {
    let t = p.trim_start_matches(['ˈ', 'ˌ']);
    for two in ["ts", "tʃ", "dz", "dʒ"] {
        if t.starts_with(two) {
            return two;
        }
    }
    t.chars().next().map_or("", |c| &t[..c.len_utf8()])
}

/// Voice the word-final obstruent cluster of `ph` (a devoiced final before a voiced onset).
fn revoice_final(ph: &str) -> String {
    let mut out = ph.to_string();
    // operate on the last phone only (clusters were devoiced as a unit; restore via pairs)
    let pairs = [("ts", "dz"), ("tʃ", "dʒ"), ("p", "b"), ("t", "d"), ("c", "ɟ"), ("k", "ɡ"), ("s", "z"), ("ʃ", "ʒ"), ("x", "h"), ("f", "v")];
    loop {
        let mut changed = false;
        for (a, b) in pairs {
            if out.ends_with(a) && !(a == "t" && (out.ends_with("ts") || out.ends_with("tʃ"))) && !(a == "s" && out.ends_with("ts")) {
                let l = out.len() - a.len();
                out.truncate(l);
                out.push_str(b);
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
        // continue only through a cluster of obstruents
        let mut chars = out.chars().rev();
        chars.next();
        match chars.next() {
            Some(c) if "ptckfsʃxbdɟɡzʒhvs".contains(c) => {}
            _ => break,
        }
        // stop after one more only if the previous char is an obstruent: handled by loop condition
        break;
    }
    out
}

/// Sentence pass: a monosyllabic preposition and its word form one phonological word; a
/// word-final obstruent is voiced before a voiced obstruent onset.
pub fn join(outs: &mut [Out]) {
    let n = outs.len();
    for k in 0..n.saturating_sub(1) {
        let (a, b) = outs.split_at_mut(k + 1);
        let prev = &mut a[k];
        // (od D1: a number follows the letter)
        let number = b.get(1).is_some_and(|x| !x.cap && ONES.contains(&x.src.as_str()));
        let cur = &mut b[0];
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() {
            continue;
        }
        let src = prev.src.as_str();
        if !PREPS.contains(&src) || (PREPS.contains(&cur.src.as_str()) && cur.src.chars().count() <= 2) {
            continue;
        }
        // od D1, na A4: the letter keeps its name
        if cur.src.chars().any(|c| !c.is_alphabetic()) || cur.cap && cur.src.chars().count() == 1 && number {
            continue;
        }
        // keep the next word's own stress when the preposition has no vowel; otherwise one unit
        // v Googli: the name in its Slovak spelling; one given in phonemes stays a word of its own
        let name = crate::names::find(&cur.src, crate::Lang::Sk);
        let word = match name {
            Some((spelling, _)) if spelling.starts_with('/') => continue,
            Some((spelling, ending)) => format!("{spelling}{ending}"),
            None => cur.src.clone(),
        };
        cur.ph = match crate::loans::respell("sk", &word) {
            Some(r) => hard(&glued(src, &r)),
            None => glued(src, &word),
        };
        prev.ph.clear();
    }
    crate::voicing(outs, PREPS, false);
    for k in 0..n.saturating_sub(1) {
        let (a, b) = outs.split_at_mut(k + 1);
        let prev = &mut a[k];
        let cur = &b[0];
        if prev.pause_after || prev.ph.is_empty() || cur.ph.is_empty() {
            continue;
        }
        let f = first_phone(&cur.ph);
        if is_voiced(f) {
            prev.ph = revoice_final(&prev.ph);
        }
    }
}

const ONES: [&str; 20] = [
    "nula", "jeden", "dva", "tri", "štyri", "päť", "šesť", "sedem", "osem", "deväť", "desať", "jedenásť", "dvanásť",
    "trinásť", "štrnásť", "pätnásť", "šestnásť", "sedemnásť", "osemnásť", "devätnásť",
];
const TENS: [&str; 10] = [
    "", "", "dvadsať", "tridsať", "štyridsať", "päťdesiat", "šesťdesiat", "sedemdesiat", "osemdesiat", "deväťdesiat",
];
const HUND: [&str; 10] = [
    "", "sto", "dvesto", "tristo", "štyristo", "päťsto", "šesťsto", "sedemsto", "osemsto", "deväťsto",
];

fn below_1000(n: u128, out: &mut Vec<String>) {
    let h = (n / 100) as usize;
    let r = (n % 100) as usize;
    if h > 0 {
        out.push(HUND[h].to_string());
    }
    if r >= 20 {
        out.push(TENS[r / 10].to_string());
        if r % 10 > 0 {
            out.push(ONES[r % 10].to_string());
        }
    } else if r > 0 || h == 0 {
        out.push(ONES[r].to_string());
    }
}

fn scale(n: u128, one: &str, few: &str, many: &str, out: &mut Vec<String>) {
    let r = n % 100;
    if n == 1 {
        out.extend([if one == "miliarda" { "jedna" } else { "jeden" }.to_string(), one.to_string()]);
        return;
    }
    below_1000(n, out);
    let form = if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&r) { few } else { many };
    out.push(form.to_string());
}

pub fn cardinal(n: u128) -> Vec<String> {
    let mut out = Vec::new();
    if n < 1000 {
        below_1000(n, &mut out);
        return out;
    }
    let mut rest = n;
    // groups: miliardy (10^9), milióny (10^6), tisíc (10^3); anything above 10^12 is read as digits
    if n >= 1_000_000_000_000 {
        return n.to_string().chars().map(|d| ONES[d.to_digit(10).unwrap() as usize].to_string()).collect();
    }
    let g = rest / 1_000_000_000;
    if g > 0 {
        scale(g, "miliarda", "miliardy", "miliárd", &mut out);
        rest %= 1_000_000_000;
    }
    let m = rest / 1_000_000;
    if m > 0 {
        scale(m, "milión", "milióny", "miliónov", &mut out);
        rest %= 1_000_000;
    }
    let t = rest / 1000;
    if t > 0 {
        if t == 1 {
            out.push("tisíc".to_string());
        } else if t < 10 && t != 1 {
            let h = ["", "", "dvetisíc", "tritisíc", "štyritisíc", "päťtisíc", "šesťtisíc", "sedemtisíc", "osemtisíc", "deväťtisíc"];
            out.push(h[t as usize].to_string());
        } else {
            below_1000(t, &mut out);
            out.push("tisíc".to_string());
        }
        rest %= 1000;
    }
    if rest > 0 {
        below_1000(rest, &mut out);
    }
    out
}

pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '%' => "percent",
        '$' => "dolárov",
        '€' => "eur",
        '£' => "libier",
        '&' => "a",
        '+' => "plus",
        '@' => "zavináč",
        '°' => "stupňov",
        '=' => "rovná sa",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    fn p(t: &str) -> String {
        G2p::new(None).phonemize(t, Lang::Sk)
    }

    #[test]
    fn rules() {
        for (w, e) in [
            ("chlieb", "xʎˈɪ̯ep"), ("ľudia", "ʎˈuɟɪ̯a"), ("ôsmy", "ˈu̯osmi"), ("mäso", "mˈæso"), ("vták", "ftˈaːk"),
            ("krv", "kˈr̩f"), ("vlk", "vˈl̩k"), ("auto", "ˈaʊto"), ("obchod", "ˈopxot"), ("kniha", "kɲˈiha"),
            ("slnko", "sˈl̩ŋko"), ("dedina", "ɟˈeɟina"), ("mesto", "mˈesto"), ("zvuk", "zvˈuk"), ("Kinshasa", "kˈinʃasa"),
            ("teória", "tˈeoːria"), ("dcéra", "tsˈeːra"), ("ďakujem", "ɟˈakujem"), ("každý", "kˈaʒdiː"),
            ("izmus", "ˈizmus"), ("dobrý deň", "dˈobriː ɟˈeɲ"), ("dievča", "ɟˈɪ̯eʊtʃa"), ("ovca", "ˈoʊtsa"),
            ("polícia", "pˈoliːtsia"), ("generácia", "ɡˈeneraːtsia"), ("teda", "tˈeda"), ("tento", "tˈento"),
            ("vtedy", "ftˈedi"), ("jeden", "jˈeden"), ("tenký", "cˈeŋkiː"), ("jedenie", "jˈeɟeɲɪ̯e"), ("deti", "ɟˈeci"),
            ("avšak", "ˈafʃak"), ("návšteva", "nˈaːfʃceva"), ("povstanie", "pˈofstaɲɪ̯e"), ("predovšetkým", "prˈedofʃetkiːm"),
        ] {
            assert_eq!(p(w).replace('ʦ', "ts").replace('ʧ', "tʃ"), e.replace('ʦ', "ts"), "{w}");
        }
    }

    #[test]
    fn loans_and_hard_endings() {
        // loan morphemes keep d t n l hard; native stems and the ne- prefix stay soft
        for (w, e) in [
            ("detektív", "dˈetektiːu̯"), ("identita", "ˈidentita"), ("študentov", "ʃtˈudentoʊ"), ("politika", "pˈolitika"),
            ("študenti", "ʃtˈudenci"), ("františek", "frˈanciʃek"), ("fungovanie", "fˈuŋɡovaɲɪ̯e"), ("angličtina", "ˈaŋɡlitʃcina"), ("chcite", "xtsˈice"), ("olivu", "ˈolivu"), ("turisti", "tˈurisci"), ("ministerka", "mˈinisterka"), ("televízia", "tˈeleviːzia"), ("charakteru", "xˈarakteru"), ("neviditeľný", "ɲˈeviɟiceʎniː"),
            ("neinteligentný", "ɲˈeinteliɡentniː"), ("kútik", "kˈuːcik"), ("nevidia", "ɲˈeviɟɪ̯a"), ("dôležitom", "dˈu̯oʎeʒitom"),
            // hard adjective case endings; the pronoun nej stays soft
            ("každej", "kˈaʒdej"), ("zelenej", "zˈeʎenej"), ("krásneho", "krˈaːsneho"), ("nej", "ɲˈej"),
            // coda v is u̯
            ("pravda", "prˈaʊda"), ("slávny", "slˈaːu̯ni"), ("ovládať", "ˈovlaːdac"),
        ] {
            assert_eq!(p(w).replace('ʦ', "ts").replace('ʧ', "tʃ"), e, "{w}");
        }
    }

    #[test]
    fn clitics_and_prepositions() {
        assert_eq!(p("v lese"), "vʎˈese");
        assert_eq!(p("a sa"), "a sa");
        // v opening the word after a preposition is f before a voiceless obstruent; hard words stay hard there
        assert_eq!(p("pre všetky"), "prˈefʃetki");
        assert_eq!(p("pre vtedajšiu"), "prˈeftedajʃɪ̯u");
        assert_eq!(p("v tejto"), "ftˈejto");
    }

    #[test]
    fn numbers_do_not_panic() {
        assert_eq!(crate::num::cardinal(2025, Lang::Sk).join(" "), "dvetisíc dvadsať päť");
        assert!(!p("1000000000000000000000").is_empty());
    }
}
