//! European Portuguese (`pt-pt`), read by the analysis of `pt.rs` with its own sounds.
//!
//! Shared with Brazil: letters to segments, stress, nasal vowels, x, and the
//! open/closed statistics of stressed e/o. Different here:
//! - unstressed vowels: a → `ɐ`, e → `ɨ` (`i` at the word start and before a
//!   vowel), o → `u`; they stay full before a coda l and in learned -ct-/-pt-
//!   stems (diretor `diɾɛtˈoɾ`);
//! - s, z, x at the end of a syllable: `ʃ`, `ʒ` before a voiced consonant and
//!   `z` before a vowel of the next word; initial es- + consonant: `ʃ` (estado);
//! - t and d stay stops before i, coda l stays `l`, strong r is `ʁ`, every
//!   other r is `ɾ`; no epenthetic vowels in clusters (advogado, ritmo);
//! - é/ó before m, n stay open (António, económico).
//!
//! Notation is that of `pt`: `ɐ̃ŋ eɪŋ iŋ oŋ ũŋ` for nasal vowels, `ɐ̃ʊ̃` = ão,
//! `eɪ` = ei, final o = `ʊ`, stress marks directly before the vowel.
//! Runs under `pt::european`, so abbreviations, units and numbers are shared.

use crate::memo::{beginnings, paired};
use std::sync::OnceLock;
use crate::Out;
use crate::pt::{Seg, analyse, base, drop_adjacent_secondary, is_open, is_v, norm_char};

pub const LETTERS: [&str; 26] = [
    "a", "be", "se", "de", "ɛ", "ɛfɨ", "ʒe", "ɐɡa", "i", "ʒɔtɐ", "kapɐ", "ɛlɨ", "emɨ", "enɨ", "ɔ", "pe", "ke", "ɛʁɨ", "ɛsɨ",
    "te", "u", "ve", "dɐbliu", "ʃiʃ", "ipsilɔn", "ze",
];

/// Function words and words whose vowels the rules cannot know.
const FIXED: &[(&str, &str)] = &[
    ("o", "ʊ"), ("os", "ʊʃ"), ("a", "ɐ"), ("as", "ɐʃ"), ("ao", "aʊ"), ("aos", "aʊʃ"), ("à", "a"), ("às", "aʃ"),
    ("do", "dʊ"), ("dos", "dʊʃ"), ("da", "dɐ"), ("das", "dɐʃ"), ("no", "nʊ"), ("nos", "nʊʃ"), ("na", "nɐ"), ("nas", "nɐʃ"),
    ("de", "dɨ"), ("que", "kɨ"), ("se", "sɨ"), ("me", "mɨ"), ("te", "tɨ"), ("lhe", "ʎɨ"), ("lhes", "ʎɨʃ"), ("vos", "vʊʃ"),
    ("e", "i"), ("em", "eɪŋ"), ("um", "ũŋ"), ("uns", "ũŋʃ"), ("com", "koŋ"), ("por", "puɾ"), ("mas", "mɐʃ"), ("ou", "ow"),
    ("num", "nũŋ"), ("dum", "dũŋ"), ("lo", "lʊ"), ("la", "lɐ"), ("los", "lʊʃ"), ("las", "lɐʃ"), ("para", "pˌɐɾɐ"), ("pra", "pɾɐ"),
    ("pelo", "pˌelʊ"), ("pela", "pˌelɐ"), ("pelos", "pˌelʊʃ"), ("pelas", "pˌelɐʃ"), ("cada", "kˌɐdɐ"),
    ("é", "ˈɛ"), ("muito", "mˈũɪŋtʊ"), ("muita", "mˈũɪŋtɐ"), ("muitos", "mˈũɪŋtʊʃ"), ("muitas", "mˈũɪŋtɐʃ"),
    ("porque", "pˈuɾkɨ"), ("porquê", "puɾkˈe"), ("você", "vɔsˈe"), ("vocês", "vɔsˈeʃ"), ("também", "tɐ̃mbˈeɪŋ"),
    ("super", "sˈupɛɾ"), ("senhora", "sɨɲˈoɾɐ"), ("senhoras", "sɨɲˈoɾɐʃ"), ("foste", "fˈoʃtɨ"), ("dona", "dˈonɐ"), ("ma", "mɐ"), ("ta", "tɐ"), ("to", "tʊ"), ("mo", "mʊ"),
    ("maior", "mɐɪˈɔɾ"), ("maiores", "mɐɪˈɔɾɨʃ"), ("ele", "ˈelɨ"), ("eles", "ˈelɨʃ"), ("esse", "ˈesɨ"), ("esses", "ˈesɨʃ"), ("este", "ˈeʃtɨ"), ("estes", "ˈeʃtɨʃ"),
    ("ideia", "idˈɐɪɐ"), ("ideias", "idˈɐɪɐʃ"), ("hoje", "ˈoʒɨ"), ("dez", "dˈɛʃ"), ("vez", "vˈeʃ"), ("ok", "okˈeɪ"),
    ("internet", "ˌiŋtɛɾnˈɛt"), ("hotel", "ɔtˈɛl"), ("hotéis", "ɔtˈɛɪʃ"), ("sob", "sˈob"), ("sub", "sˈubɨ"), ("kit", "kˈitɨ"), ("site", "sˈaɪtɨ"), ("sites", "sˈaɪtɨʃ"), ("online", "ˌɔnlˈaɪnɨ"), ("software", "sˈɔftwɛɾ"),
    ("email", "imˈeɪlɨ"), ("facebook", "fˈeɪsbuk"), ("google", "ɡˈuɡɛl"), ("youtube", "jutˈubɨ"), ("ex", "ˈɐɪʃ"),
];

pub(crate) fn is_fixed(w: &str) -> bool {
    fixed(w).is_some()
}

/// Unstressed vowels that keep their quality because two vowels or a lost
/// consonant once stood there: (start of the word, letter index, phone).
const FULL: &[(&str, usize, &str)] = &[
    ("padei", 1, "a"), ("padar", 1, "a"), ("sadi", 1, "a"), ("vadi", 1, "a"), ("caveir", 1, "a"), ("aquec", 3, "ɛ"), ("esquece", 4, "ɛ"), ("esquecid", 4, "ɛ"),
    ("prega", 2, "ɛ"), ("prego", 2, "ɛ"), ("credor", 2, "ɛ"), ("corad", 1, "ɔ"), ("corar", 1, "ɔ"), ("invasor", 3, "a"), ("adota", 2, "ɔ"), ("adoç", 2, "ɔ"),
    ("adopt", 2, "ɔ"), ("setor", 1, "ɛ"), ("espetác", 3, "ɛ"), ("especta", 3, "ɛ"), ("espetador", 3, "ɛ"), ("lecion", 1, "ɛ"), ("direcion", 3, "ɛ"), ("selecion", 3, "ɛ"),
    ("colecion", 3, "ɛ"), ("ação", 0, "a"), ("ações", 0, "a"), ("reaç", 2, "a"), ("reag", 2, "a"), ("interag", 5, "a"), ("interaç", 5, "a"), ("interativ", 5, "a"),
    ("fatura", 1, "a"), ("fator", 1, "a"), ("redaç", 3, "a"), ("redat", 3, "a"), ("fraç", 2, "a"), ("fratur", 2, "a"), ("trator", 2, "a"), ("batism", 1, "a"),
    ("batiz", 1, "a"), ("noturn", 1, "ɔ"), ("sozinh", 1, "ɔ"), ("republic", 1, "ɛ"), ("públic", 1, "u"), ("normal", 1, "ɔ"), ("normas", 1, "ɔ"), ("normat", 1, "ɔ"),
    ("procur", 2, "ɔ"), ("proxim", 2, "ɔ"), ("aproxim", 3, "ɔ"), ("econom", 2, "ɔ"), ("amanhã", 0, "a"), ("além", 0, "a"), ("proib", 2, "uɪ"), ("depoiment", 3, "uɪ"),
    ("absor", 2, "ɔ"),
];

/// First members of learned compounds, whose vowels all stay full: every pretonic
/// e, o, a inside is ɛ, ɔ, a (fotografia fˌɔtɔɡɾɐfˈiɐ, telemóvel tˌɛlɛmˈɔvɛl).
const COMBINING: &[&str] = &[
    "aero", "afro", "agro", "alelo", "anarco", "antropo", "artro", "astro", "auto", "bio", "cardio", "ciber",
    "ciclo", "cripto", "crio", "cromo", "xilo", "crono", "dermo", "eco", "eletro", "electro", "endo", "etno",
    "ferro", "fito", "fono", "foto", "gastro", "geo", "hetero", "hidro", "hiper", "hipo", "homo", "macro",
    "maxi", "mega", "micro", "mono", "morfo", "moto", "multi", "nano", "narco", "neo", "neuro", "paleo",
    "petro", "piro", "poli", "proto", "pseudo", "psico", "radio", "retro", "rino", "rodo", "socio", "super",
    "tecno", "tele", "termo", "turbo", "video", "xeno", "zoo",
];

/// Stems with a c or p that is no longer written before the t (objeto, projetar,
/// afetar); the capital marks the vowel it keeps open.
const LOST_C: &[&str] = &[
    "jEt", "afEt", "efEt", "infEt", "detEt", "selEt", "arquitEt", "dialEt", "conEt", "dirEt", "reflEt", "colEtiv",
    "perspEt", "respEtiv",
];

fn vowel_glide(s: &Seg) -> &'static str {
    match (s.v, s.glide) {
        ('i', 'i') => "",
        (_, 'i') => "ɪ",
        ('o', 'u') => "w",
        (_, 'u') => "ʊ",
        _ => "",
    }
}

// ==== Wiktionary only (CC BY-SA): no second source backs these; empty the lists to take them out ====
/// More of [`FULL`].
const FULL_DEV: &[(&str, usize, &str)] = &[
    ("atraç", 3, "a"), ("interat", 3, "ɛ"),
    ("repúblic", 1, "ɛ"), ("especul", 3, "ɛ"), ("espetac", 3, "ɛ"), ("interaç", 3, "ɛ"), ("interag", 3, "ɛ"), ("interfa", 3, "ɛ"), ("intercâ", 3, "ɛ"), ("intercul", 3, "ɛ"),
    ("intercon", 3, "ɛ"), ("interlig", 3, "ɛ"), ("inativ", 2, "a"), ("inaç", 2, "a"), ("traçã", 2, "a"), ("contraç", 5, "a"), ("extraç", 4, "a"), ("subtraç", 5, "a"),
    ("distraç", 5, "a"), ("abstraç", 5, "a"), ("interpes", 3, "ɛ"), ("interpla", 3, "ɛ"), ("intergal", 3, "ɛ"), ("intersex", 3, "ɛ"), ("interuni", 3, "ɛ"), ("interdisc", 3, "ɛ"),
    ("interamer", 3, "ɛ"), ("interest", 3, "ɛ"), ("internaut", 3, "ɛ"), ("ecol", 0, "ɛ"), ("helic", 1, "ɛ"), ("helip", 1, "ɛ"), ("herbi", 1, "ɛ"), ("herbí", 1, "ɛ"),
    ("hercúl", 1, "ɛ"), ("hebre", 1, "ɛ"), ("ergon", 0, "ɛ"), ("hierar", 2, "ɛ"), ("retific", 1, "ɛ"), ("retang", 1, "ɛ"), ("retâng", 1, "ɛ"), ("tecla", 1, "ɛ"),
    ("vetor", 1, "ɛ"), ("letiv", 1, "ɛ"), ("poetis", 2, "ɛ"), ("quietu", 3, "ɛ"), ("inquiet", 5, "ɛ"), ("metacar", 1, "ɛ"), ("metatar", 1, "ɛ"), ("metalin", 1, "ɛ"),
    ("fetich", 1, "ɛ"), ("robó", 1, "ɔ"), ("robô", 1, "ɔ"), ("cocaín", 1, "ɔ"), ("toxic", 1, "ɔ"), ("toxid", 1, "ɔ"), ("intoxic", 3, "ɔ"), ("desintoxic", 6, "ɔ"),
    ("cognit", 1, "ɔ"), ("cogniç", 1, "ɔ"), ("dogmá", 1, "ɔ"), ("nordeste", 1, "ɔ"), ("nortenh", 1, "ɔ"), ("noroes", 1, "ɔ"), ("anormal", 2, "ɔ"), ("paranormal", 5, "ɔ"),
    ("dorsa", 1, "ɔ"), ("somente", 1, "ɔ"), ("performa", 4, "ɔ"), ("proteín", 2, "ɔ"), ("protóti", 2, "ɔ"), ("doravant", 1, "ɔ"), ("bolsonar", 4, "ɔ"), ("apocal", 2, "ɔ"),
    ("apoplé", 2, "ɔ"), ("motel", 1, "ɔ"), ("forró", 1, "ɔ"), ("boné", 1, "ɔ"), ("dominó", 1, "ɔ"), ("rodapé", 1, "ɔ"), ("croché", 2, "ɔ"), ("megaloman", 5, "ɔ"),
];
/// More of [`COMBINING`].
const COMBINING_DEV: &[&str] = &[
    "quimio", "onco",
];
/// More of [`LOST_C`].
const LOST_C_DEV: &[&str] = &[
    "frAção", "frAcion", "quefAç", "refAção", "lefAç", "mefAç", "frAtor", "trAtor", "atrAtiv", "abstrAcion", "reAtiv", "reAtor",
    "radioAtiv", "retroAtiv", "hiperAtiv", "interAtiv", "desAtiv", "invAsiv", "invAdir", "evAsiv", "suAsiv", "suAsão", "fAscis", "rAcis",
    "mArxis", "nAzis", "nAzif", "mAquilh", "mAquet", "engrAx", "cAptur", "inflAcion", "inflAção", "cAchê", "chAlé", "chAssi",
    "crAchá", "bAlé", "bAguet", "rAquet", "cAssete", "cAmião", "cAmion", "cAbine", "bAtista", "cAviar", "elEtric", "elEtrif",
    "elEtriz", "atlEtis", "arrefEc", "israElit", "molEcul",
];
// ==== end: Wiktionary only (CC BY-SA) ====

/// Phonemize one lower-case word (hyphen/apostrophe parts one by one).
pub fn word(lw: &str) -> String {
    let parts: Vec<&str> = lw.split(['-', '\'', '’']).filter(|p| p.chars().any(crate::chars::letter)).collect();
    let mut out = String::new();
    for (k, p) in parts.iter().enumerate() {
        let elided = p.chars().count() == 1 && k + 1 < parts.len() && !p.chars().any(is_v) && lw.contains(['\'', '’']);
        let ph = if elided { if *p == "c" { "s".into() } else { p.to_string() } } else { word_one(p) };
        link(&mut out, &ph);
        out.push_str(&ph);
    }
    drop_adjacent_secondary(&out)
}

/// A final ʃ before the next word (or part): z before a vowel, ʒ before a voiced consonant.
fn link(prev: &mut String, next: &str) {
    if !prev.ends_with('ʃ') {
        return;
    }
    let first = next.chars().find(|&c| c != 'ˈ' && c != 'ˌ').unwrap_or(' ');
    let rep = if "aeiouɐɛɔʊɪɨũõj".contains(first) {
        'z'
    } else if "wbdɡvmnlʒzʁɾʎɲ".contains(first) {
        'ʒ'
    } else {
        return;
    };
    prev.pop();
    prev.push(rep);
}

fn fixed(w: &str) -> Option<&'static str> {
    paired!(w, &'static str, FIXED)
}

fn word_one(w: &str) -> String {
    let raw: String = w.to_lowercase().chars().filter(|c| crate::chars::letter(*c)).collect();
    if let Some(p) = fixed(&raw) {
        return p.to_string();
    }
    let lw: String = raw.chars().map(norm_char).collect();
    if lw.is_empty() {
        return String::new();
    }
    if !lw.chars().any(is_v) {
        if let Some(sp) = crate::spell::spell(&lw, crate::Lang::Pt) {
            return sp;
        }
    }
    // -mente and -zinho leave the vowels of the base word as they are (belamente, avozinha)
    if let Some(stem) = lw.strip_suffix("mente").filter(|s| s.chars().filter(|&c| is_v(c)).count() >= 2) {
        let mut out = full(&crate::pt::adverb_stem(stem)).replace('ˈ', "ˌ");
        link(&mut out, "m"); // felizmente: ʒm
        return out + "mˈeɪŋtɨ";
    }
    for suf in ["zinho", "zinha", "zinhos", "zinhas", "zito", "zita", "zitos", "zitas"] {
        if let Some(stem) = lw.strip_suffix(suf).filter(|s| {
            s.ends_with(['ã', 'é', 'ê', 'ó', 'ô', 'á', 'r', 'l']) || s.ends_with("ão") || s.ends_with("eu") || s.ends_with("em") || s.ends_with("ai") || s.ends_with("ãe")
        }) {
            return format!("{}{}", full(stem).replace('ˈ', "ˌ"), full(suf));
        }
    }
    full(&lw)
}

fn full(lw: &str) -> String {
    let c: Vec<char> = crate::chars::vec(&lw);
    let n = lw.len();
    let (mut segs, pidx) = analyse(lw, &c, true);
    let Some(pidx) = pidx else {
        return segs.iter().map(|s| &*s.ph).collect();
    };
    let nk: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| s.nucleus).map(|(i, _)| i).collect();
    let primary = nk.iter().position(|&x| x == pidx).unwrap_or(0);
    let last = nk[nk.len() - 1];
    // ---- consonants ----
    for k in 0..segs.len() {
        if segs[k].nucleus {
            continue;
        }
        let next = segs.get(k + 1);
        let coda = next.is_none_or(|x| !x.nucleus && !matches!(&*x.ph, "j" | "w"));
        let after_k = k > 0 && segs[k - 1].ph == "k" && next.is_none();
        let rep = match &*segs[k].ph {
            "x" => "ʁ",
            "ɾə" | "r" => "ɾ",
            "lj" => "ʎ",
            // the first half of ʃs (nascer) and ʃ itself stay
            "s" | "z" if coda && !after_k => match next.map(|x| &*x.ph) {
                Some("z") => "",
                Some("b" | "d" | "ɡ" | "v" | "m" | "n" | "l" | "x" | "r" | "ɾ" | "ʁ" | "ʒ" | "lj" | "ɲ") => "ʒ",
                // one of two (pizza), ʃs is written by the analysis
                Some("s") => "",
                _ => "ʃ",
            },
            _ => continue,
        };
        segs[k].ph = rep.into();
    }
    // doubled letters are one sound (pizza, Rousseff)
    for k in 1..segs.len() {
        if !segs[k].nucleus && !segs[k - 1].nucleus && segs[k].ph == segs[k - 1].ph {
            segs[k - 1].ph = "".into();
        }
    }
    // ---- vowels ----
    for (k, &ix) in nk.iter().enumerate() {
        let s = &segs[ix];
        let stressed = k == primary;
        let next = c.get(s.pos + s.len).copied().unwrap_or('#');
        let next2 = c.get(s.pos + s.len + 1).copied().unwrap_or('#');
        let coda_l = next == 'l' && !is_v(next2) && next2 != 'h' && next2 != 'l';
        // final: nothing but s after the vowel
        let fin = ix == last && matches!(c[s.pos + s.len..], [] | ['s']);
        // the vowel of a final syllable closed by r, l, n, x, t
        let closed_final = ix == last && k > primary && !fin;
        let before_vowel = segs.get(ix + 1).is_some_and(|x| x.nucleus);
        let ph: String = if s.acc == 3 {
            match (s.v, s.glide) {
                ('a', 'o') => "ɐ̃ʊ̃".into(),
                ('a', 'e') | ('a', 'i') => "ɐ̃ɪ".into(),
                ('o', 'e') => "õɪ".into(),
                ('o', _) => "õ".into(),
                _ => "ɐ̃".into(),
            }
        } else if s.nasal == 'F' && s.v == 'a' {
            "ɐ̃ʊ̃".into()
        } else if s.nasal == 'ŋ' && ix == last && next == 'n' && next2 == '#' && k > primary {
            // hífen, líquen, cólon: a full vowel and n
            format!("{}n", match s.v { 'e' => "ɛ", 'o' => "ɔ", 'a' => "a", _ => "i" })
        } else if s.nasal == 'ŋ' && ix == last && stressed && next == 'n' && next2 == '#' && s.v == 'a' {
            // loans in a stressed -an: Ivan, van
            "an".into()
        } else if s.nasal != '\0' {
            let core = match s.v { 'a' => "ɐ̃", 'e' => "eɪ", 'i' => "i", 'o' => "o", _ => "ũ" };
            format!("{core}{}", if s.nasal == 'm' { 'm' } else { 'ŋ' })
        } else {
            let open = match s.acc {
                // -eia: the acute of ideia is gone from the spelling, the vowel is closed either way
                1 => true,
                0 if s.v == 'e' && s.glide == 'i' => false,
                2 => false,
                // tivemos, fizemos (strong preterites); blog, set, pop: closed by a final stop
                0 if stressed && lw.ends_with("emos") && ["tiv", "fiz", "diss", "troux", "soub", "pud", "quis", "houv", "vi"].iter().any(|x| lw[..lw.len() - 4].ends_with(x)) => true,
                0 if stressed && ix == last && matches!(next, 'b' | 'p' | 't' | 'd' | 'k' | 'c' | 'g') => true,
                _ => stressed && matches!(s.v, 'e' | 'o') && crate::endings::said(s.pos, is_open(lw, &c, s.pos)),
            };
            let v = match s.v {
                'a' if stressed || s.acc != 0 => if s.nasal_onset && s.glide == '\0' && s.acc != 1 { "ɐ" } else { "a" },
                'a' => if coda_l || closed_final || s.glide != '\0' || next == 'g' && next2 == 'n' { "a" } else { "ɐ" },
                'e' if stressed || s.acc != 0 => if open { "ɛ" } else { "e" },
                'e' if s.glide != '\0' => "e",
                'e' if fin => "ɨ",
                // líderes, cadáveres
                'e' if k > primary && c[s.pos + s.len..] == ['r', 'e', 's'] => "ɛ",
                // técnico, conexão: closed by a stop
                'e' if stop_coda(&c, s.pos + 1) || c[s.pos + 1..].starts_with(&['x']) && segs.get(ix + 1).is_some_and(|x| x.ph == "k") => "ɛ",
                'e' if coda_l || closed_final => "ɛ",
                // cafeína, veículo keep it apart from the i
                'e' if before_vowel && matches!(next, 'i' | 'í') => "e",
                // -iedade
                'e' if ix > 0 && segs[ix - 1].v == 'i' && lw_at(&c, s.pos, "edad") => "ɛ",
                'e' if before_vowel => "i",
                // espaço, estado, excelente: the vowel is lost before s, x + consonant
                'e' if s.pos == 0 && c[0] == 'e' && matches!(next, 's' | 'x') && !is_v(next2) && next2 != 's' && next2 != '#' => "",
                'e' if s.pos == 0 || s.pos == 1 && c[0] == 'h' => "i",
                'e' if learned(&c, s.pos + s.len) => "ɛ",
                'e' => "ɨ",
                'o' if stressed || s.acc != 0 => if open { "ɔ" } else { "o" },
                'o' if s.glide != '\0' => "o",
                'o' if fin => "ʊ",
                // solteiro, oficial, desocupar
                'o' if coda_l || closed_final || s.pos == 0 || s.pos == 1 && c[0] == 'h' || s.pos == 3 && lw.starts_with("des") => "ɔ",
                'o' => "u",
                'i' => "i",
                _ => "u",
            };
            format!("{v}{}", vowel_glide(s))
        };
        segs[ix].ph = ph.into();
    }
    // -ie at the end is one i: série, superfície
    if let [.., g, e] = &mut segs[..] {
        if g.ph == "j" && e.ph == "ɨ" {
            g.ph = "".into();
            e.ph = "i".into();
        }
    }
    // -logia, -grafia, -nomia, -grama have reduced vowels before them (futuɡɾɐfˈiɐ)
    let combining = beginnings!(lw, COMBINING, COMBINING_DEV)
        .filter(|p| {
            lw.strip_prefix(*p).is_some_and(|rest| {
                n > p.len() + 2
                    && !["log", "lóg", "graf", "gráf", "gram", "nom", "nóm", "r"].iter().any(|x| rest.starts_with(x))
                    && !(*p == "tele" && ["fo", "fó", "fé", "vis", "gr"].iter().any(|x| rest.starts_with(x)))
                    && !(*p == "retro" && rest.starts_with("ce")) && !(*p == "petro" && rest.starts_with('l')) && !(*p == "auto" && ["mát", "mat", "móv", "mobil", "mot"].iter().any(|x| rest.starts_with(x)))
                    && !(*p == "hipo" && ["tec", "tét"].iter().any(|x| rest.starts_with(x))) && !(*p == "euro" && rest.starts_with('p')) && !(*p == "poli" && ["men", "mé", "né", "niz", "tic", "tiq", "tiz", "tól"].iter().any(|x| rest.starts_with(x)))
                    && !(*p == "poli" && rest.starts_with(['c', 'd', 'r']) || *p == "super" && rest.starts_with(['a', 'i', 'f', 'l', 'á']))
            })
        })
        .map(|p| p.len())
        .max()
        .unwrap_or(0);
    for &ix in nk.iter().take_while(|&&ix| ix < pidx) {
        let s = &mut segs[ix];
        if s.glide != '\0' || s.nasal != '\0' || s.acc != 0 {
            continue;
        }
        let lost_c = matches!(s.v, 'e' | 'a' | 'o') && lost_c_at(&c, s.pos);
        if s.pos < combining && (s.pos > 0 || s.v != 'e' || lw.starts_with("eco") || lw.starts_with("etno")) || lost_c {
            s.ph = match s.v {
                'a' if lost_c => "a",
                'e' if lw.starts_with("video") => "i",
                'e' => "ɛ",
                'o' => "ɔ",
                'a' if s.pos + 1 != combining && !lw.starts_with("aero") => "a",
                _ => continue,
            }
            .into();
        }
    }
    // escolinha, festinha: the open vowel of escola, festa stays
    if let Some(b) = crate::pt::diminutive_base(lw) {
        let bc: Vec<char> = crate::chars::vec(&b);
        if let (bs, Some(bx)) = analyse(&b, &bc, true) {
            let s = &bs[bx];
            if matches!(s.v, 'e' | 'o') && s.glide == '\0' && s.nasal == '\0' && s.acc != 2 && (s.acc == 1 || is_open(&b, &bc, s.pos)) {
                if let Some(&ix) = nk.iter().find(|&&ix| segs[ix].pos == s.pos && ix != pidx) {
                    segs[ix].ph = if s.v == 'e' { "ɛ" } else { "ɔ" }.into();
                }
            }
        }
    }
    let first = lw.as_bytes().first();
    for (pre, at, ph) in FULL.iter().chain(FULL_DEV) {
        if pre.as_bytes().first() == first && lw.starts_with(pre) {
            if let Some(&ix) = nk.iter().find(|&&ix| segs[ix].pos == *at && ix != pidx && segs[ix].nasal == '\0' && (segs[ix].glide == '\0' || ph.chars().count() > 1)) {
                segs[ix].ph = (*ph).into();
            }
        }
    }
    // ---- stress marks ----
    let mut out = String::with_capacity(lw.len() * 2);
    for (ix, s) in segs.iter().enumerate() {
        if ix == pidx {
            out.push('ˈ');
        } else if s.nucleus && !s.ph.is_empty() {
            let k = nk.iter().position(|&x| x == ix).unwrap_or(0);
            if k < primary && k % 2 == 0 && primary - k >= 2 {
                out.push('ˌ');
            }
        }
        out.push_str(&s.ph);
    }
    out
}

/// Does one of the stems of `LOST_C` stand around letter `pos`, with its capital on that letter?
fn lost_c_at(c: &[char], pos: usize) -> bool {
    // the letters of each stem and the place of its capital
    static STEMS: OnceLock<Vec<(Vec<char>, usize)>> = OnceLock::new();
    let stems = STEMS.get_or_init(|| {
        let letters = |x: &str| x.chars().map(|x| x.to_ascii_lowercase()).collect();
        LOST_C.iter().chain(LOST_C_DEV).filter_map(|x| Some((letters(x), x.find(['E', 'A', 'O'])?))).collect()
    });
    stems.iter().any(|(x, k)| x[*k] == c[pos] && pos >= *k && c[pos - k..].starts_with(x))
}

/// Does `pat` stand in the word at letter `i`?
fn lw_at(c: &[char], i: usize, pat: &str) -> bool {
    stands_at(c, i, pat.chars())
}

/// The letters `p` from letter `i` on. Every table row is asked for every vowel, so nothing is allocated here.
fn stands_at(c: &[char], i: usize, mut p: impl Iterator<Item = char>) -> bool {
    c.get(i..).is_some_and(|c| {
        let mut c = c.iter();
        p.all(|x| c.next() == Some(&x))
    })
}

/// A stop that closes the syllable: before another consonant, but not in a cluster with l, r, h.
fn stop_coda(c: &[char], i: usize) -> bool {
    matches!(c.get(i), Some('c' | 'p' | 't' | 'g' | 'b' | 'd')) && c.get(i + 1).is_some_and(|&x| !is_v(x) && !matches!(x, 'l' | 'r' | 'h')) && c.get(i) != c.get(i + 1)
}

/// -etor, -etivo, -eção, -eccion-: e kept open by a c that is no longer written or read.
fn learned(c: &[char], i: usize) -> bool {
    let rest: String = c[i..].iter().map(|&x| base(x)).collect();
    ["tor", "tiv", "çao", "çoes", "ctor", "ctiv", "cçao", "cçoes", "ccion"].iter().any(|x| rest.starts_with(x)) && i >= 3
}

/// Sentence pass: a final ʃ is z before a vowel, ʒ before a voiced consonant
/// (os amigos -> ʊz ɐmˈiɡʊʃ, os dias -> ʊʒ dˈiɐʃ).
pub fn join(words: &mut [Out]) {
    for k in 1..words.len() {
        let (a, b) = words.split_at_mut(k);
        let prev = &mut a[k - 1];
        if !prev.pause_after && !b[0].ph.is_empty() {
            link(&mut prev.ph, &b[0].ph);
        }
    }
}

/// Number words that differ from Brazil: 14, 16, 17, 19, and the long scale (10^9 = mil milhões).
pub fn cardinal(n: u128) -> Vec<String> {
    let fix = |v: Vec<String>| -> Vec<String> {
        v.into_iter()
            .map(|w| match w.as_str() {
                "quatorze" => "catorze".into(),
                "dezesseis" => "dezasseis".into(),
                "dezessete" => "dezassete".into(),
                "dezenove" => "dezanove".into(),
                _ => w,
            })
            .collect()
    };
    if n < 1_000_000_000 {
        return fix(crate::pt::cardinal_br(n));
    }
    let mut out = Vec::new();
    let mut rest = n;
    for (value, sg, pl) in [
        (10u128.pow(24), "quatrilião", "quatriliões"),
        (10u128.pow(18), "trilião", "triliões"),
        (10u128.pow(12), "bilião", "biliões"),
        (10u128.pow(6), "milhão", "milhões"),
    ] {
        let q = rest / value;
        if q > 0 {
            out.extend(fix(crate::pt::cardinal_br(q)));
            out.push(if q == 1 { sg } else { pl }.into());
            rest %= value;
        }
    }
    if rest > 0 {
        if rest < 100 || rest < 1000 && rest % 100 == 0 {
            out.push("e".into());
        }
        out.extend(fix(crate::pt::cardinal_br(rest)));
    }
    out
}

/// A heteronym reading listed in Brazilian phones: only the quality of its stressed vowel is used.
pub fn reading(rule: &str, listed: &str) -> String {
    let q = listed.split('ˈ').nth(1).and_then(|r| r.chars().next());
    match (rule.split_once('ˈ'), q) {
        (Some((a, b)), Some(q)) if matches!(q, 'e' | 'ɛ' | 'o' | 'ɔ') && b.starts_with(['e', 'ɛ', 'o', 'ɔ']) => {
            format!("{a}ˈ{q}{}", b.chars().skip(1).collect::<String>())
        }
        _ => rule.to_string(),
    }
}

#[cfg(test)]
crate::memo::agree!(
    paired[&'static str](FIXED),
    beginnings(COMBINING, COMBINING_DEV),
);

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn words() {
        let g = G2p::new(None);
        for (w, p) in [
            ("estado", "ʃtˈadʊ"),
            ("cidade", "sidˈadɨ"),
            ("pessoa", "pɨsˈoɐ"),
            ("nascer", "nɐʃsˈeɾ"),
            ("Brasil", "bɾɐzˈil"),
            ("telemóvel", "tˌɛlɛmˈɔvɛl"),
            ("tecnologia", "tˌɛknuluʒˈiɐ"),
            ("advogado", "ˌɐdvuɡˈadʊ"),
            ("António", "ɐ̃ŋtˈɔnjʊ"),
            ("série", "sˈɛɾi"),
            ("diretor", "dˌiɾɛtˈoɾ"),
            ("rapidamente", "ʁˌapidɐmˈeɪŋtɨ"),
            ("felizmente", "fɨliʒmˈeɪŋtɨ"),
        ] {
            assert_eq!(g.phonemize(w, Lang::PtPt), p, "{w}");
        }
    }

    #[test]
    fn sentence_and_scope() {
        let g = G2p::new(None);
        assert_eq!(g.phonemize("os amigos", Lang::PtPt), "ʊz ɐmˈiɡʊʃ");
        assert_eq!(g.phonemize("os dias", Lang::PtPt), "ʊʒ dˈiɐʃ");
        // the European reading ends with the call
        assert_eq!(g.phonemize("cidade", Lang::Pt), "sidˈaʤy");
    }

    #[test]
    fn numbers() {
        assert_eq!(super::cardinal(16).join(" "), "dezasseis");
        assert_eq!(super::cardinal(1_000_000_000).join(" "), "mil milhões");
        assert_eq!(super::cardinal(2_000_000_019).join(" "), "dois mil milhões e dezanove");
        assert_eq!(super::cardinal(10u128.pow(12)).join(" "), "um bilião");
    }

    #[test]
    fn stems_of_the_lost_c() {
        let list = super::LOST_C.iter().chain(super::LOST_C_DEV);
        for w in list.clone().flat_map(|x| [x.to_lowercase(), format!("re{}s", x.to_lowercase()), x[1..].to_lowercase()]) {
            let c: Vec<char> = w.chars().collect();
            for pos in 0..c.len() {
                // the word with a capital at this letter has the stem as it is written
                let marked: String = c.iter().enumerate().map(|(i, c)| if i == pos { c.to_ascii_uppercase() } else { *c }).collect();
                let plain = matches!(c[pos], 'e' | 'a' | 'o') && list.clone().any(|x| marked.contains(x));
                assert_eq!(super::lost_c_at(&c, pos), plain, "{w} {pos}");
            }
        }
    }
}
