//! French words in -ent that are a noun or adjective /ɑ̃/ and a verb in the third person plural with a silent ending: `le couvent`,
//! `les poules couvent`; `un marché émergent`, `des idées émergent`.
//!
//! The words and their two readings are the -ent rows of `data/hetero_fr.tsv`. What stands before the word decides:
//!
//! * the verb after ils, elles, qui, after the pronouns that only a verb can follow (ne, se, y), and after a plural noun phrase or quantifier
//!   (`mes parents résident`, `beaucoup résident`), since a noun or adjective in -ent without -s is singular. A complement may stand between
//!   (`les magasins de la ville ferment`), if the word cannot belong to the complement: a noun after a noun, or a masculine adjective after a
//!   feminine;
//! * else the noun or adjective, or `il pressent`, which sounds like one.

use crate::Out;

/// Words that are a noun only, or nearly so: after another noun they are the verb.
const NOUNS: &[&str] = &["couvent", "président", "résident", "ferment", "affluent", "confluent"];

const SINGULAR: &[&str] = &[
    "un", "une", "le", "la", "l", "ce", "cet", "cette", "mon", "ma", "ton", "ta", "son", "sa", "notre", "votre", "leur", "chaque", "quel", "quelle", "aucun", "aucune", "du", "au", "tout", "toute",
];
const FEMININE: &[&str] = &["une", "la", "cette", "ma", "ta", "sa", "quelle", "aucune", "toute"];
const PLURAL: &[&str] = &[
    "les", "des", "ces", "mes", "tes", "ses", "nos", "vos", "leurs", "aux", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "cent", "mille", "plusieurs", "quelques", "certains", "certaines", "différents",
    "différentes", "divers", "diverses", "nombreux", "nombreuses", "quels", "quelles",
];
/// A quantifier or pronoun that is a plural subject by itself.
const MANY: &[&str] = &["beaucoup", "plupart", "certains", "certaines", "plusieurs", "tous", "toutes", "ceux-ci", "ceux-là", "celles-ci", "celles-là", "quelques-uns", "quelques-unes", "ceux", "celles", "autres", "uns", "unes"];
const PREPOSITIONS: &[&str] = &["de", "d", "à", "dans", "sur", "en", "par", "pour", "avec", "sans", "chez", "sous", "entre", "vers", "contre", "depuis", "pendant", "après", "avant", "derrière", "devant", "parmi", "selon"];
/// Words in -s or -x that are no plural noun after a plural determiner: verbs, adverbs and the nouns of time (deux ans président).
const NO_PLURAL: &[&str] = &[
    "suis", "es", "êtes", "sommes", "étais", "serais", "serez", "seras", "deviens", "sens", "parais", "rends", "très", "plus", "moins", "pas", "jamais", "toujours", "parfois", "fois", "dans", "sans", "sous", "vers", "dès", "après", "puis",
    "alors", "mais", "vous", "nous", "ans", "années", "jours", "mois", "heures", "reprises", "depuis", "assez", "trop", "deux", "trois", "six", "dix", "ailleurs", "volontiers", "certes", "envers", "hors", "lors", "près", "auprès", "exprès", "désormais",
];
const ADVERBS: &[&str] = &["souvent", "toujours", "aussi", "parfois", "maintenant", "presque", "encore", "déjà", "tous", "toutes", "ici", "là", "également", "donc", "même", "mêmes", "tellement", "aujourd'hui", "désormais", "ensemble", "ensuite", "actuellement"];

/// Masculine adjectives before their noun.
const BEFORE: &[&str] = &[
    "ancien", "nouveau", "futur", "premier", "second", "deuxième", "troisième", "petit", "grand", "jeune", "vieux", "actuel", "même", "seul", "autre", "prochain", "dernier", "beau", "bon", "propre", "célèbre", "vice", "simple", "certain",
    "mauvais", "gros", "pauvre", "tel", "faux", "vrai", "principal", "cher", "brave", "puissant", "excellent",
];

/// The word without an elided one before it: d'un, qu'ils, l'école.
fn split(src: &str) -> (&str, &str) {
    match src.find(['\'', '’']) {
        Some(i) if src.len() > i + 1 && matches!(&src[..i], "d" | "l" | "qu" | "n" | "s" | "m" | "t" | "j" | "c" | "lorsqu" | "puisqu" | "quoiqu" | "jusqu") => {
            let rest = &src[i..];
            (&src[..i], &rest[rest.chars().next().map_or(0, char::len_utf8)..])
        }
        _ => ("", src),
    }
}

fn plural_noun(w: &str) -> bool {
    w.ends_with(['s', 'x']) && w.chars().count() > 3 && !NO_PLURAL.contains(&w) && !["ais", "ons"].iter().any(|e| w.ends_with(e) && w.chars().count() < 6)
        || matches!(w, "gens" | "yeux" | "cas" | "bus" | "os")
}

struct Phrase {
    plural: bool,
    feminine: bool,
    /// the preposition before it
    dependent: bool,
    /// index of its first word
    start: usize,
}

/// The noun phrase that ends with word `e`: a determiner and a few words; `None` when a verb or a pause stands there.
fn phrase(w: &[(&str, &str)], pause: &[bool], e: usize) -> Option<Phrase> {
    let many = plural_noun(w[e].1);
    for d in (e.saturating_sub(if many { 6 } else { 4 })..=e).rev() {
        if d < e && pause[d] {
            return None;
        }
        let (elided, word) = w[d];
        let before = |d: usize| d > 0 && !pause[d - 1] && (PREPOSITIONS.contains(&w[d - 1].1) || w[d - 1].1 == "et");
        // d'autres, l'école, d'un pays
        let here = if SINGULAR.contains(&word) || PLURAL.contains(&word) { word } else { elided };
        if d < e || here == "l" || here == "d" {
            if here == "l" {
                return Some(Phrase { plural: false, feminine: false, dependent: before(d), start: d });
            }
            if PLURAL.contains(&here) {
                // (des and aux are de les, à les: whatever they depend on, the phrase is plural)
                return Some(Phrase { plural: plural_noun(w[e].1), feminine: false, dependent: elided == "d" || here == "aux" || before(d), start: d });
            }
            if SINGULAR.contains(&here) {
                return Some(Phrase { plural: false, feminine: FEMININE.contains(&here), dependent: elided == "d" || matches!(here, "du" | "au") || before(d), start: d });
            }
        }
        // beaucoup de gens, la plupart des gens; en Afrique, de Paris
        if matches!(word, "de") || elided == "d" {
            let many = d > 0 && matches!(w[d - 1].1, "beaucoup" | "plupart" | "nombre" | "milliers" | "millions" | "centaines" | "dizaines" | "tant" | "peu" | "plein" | "combien" | "trop") || plural_noun(w[e].1);
            // de temps violent, pas de prix équivalent
            let many = many && !matches!(w[e].1, "temps" | "prix" | "choix" | "cas" | "pays" | "corps" | "poids" | "cours" | "discours" | "succès" | "bois");
            return Some(Phrase { plural: many && plural_noun(w[e].1), feminine: false, dependent: !many, start: d });
        }
        if d < e && matches!(word, "en" | "à" | "chez") {
            return Some(Phrase { plural: false, feminine: false, dependent: true, start: d });
        }
        // a verb, a participle or an adverb ends the search
        if (d < e || e == 0 || !SINGULAR.contains(&w[e - 1].1) && !PLURAL.contains(&w[e - 1].1)) && !(SINGULAR.contains(&word) || PLURAL.contains(&word)) && (["ent", "ont", "é", "er", "ez", "ait", "aient"].iter().any(|x| word.ends_with(x)) || matches!(word, "est" | "sont" | "a" | "mais" | "que" | "qui" | "où") || matches!(word, "et" | "ou") && !many) {
            return None;
        }
    }
    None
}

/// Is word `k` of the sentence the verb?
fn verb(w: &[(&str, &str)], pause: &[bool], k: usize) -> bool {
    let (elided, word) = w[k];
    if matches!(elided, "n" | "s" | "m" | "t") {
        return true;
    }
    let after = w.get(k + 1).is_some_and(|x| PLURAL.contains(&x.1)) && !pause[k];
    // qu'émergent les propriétés
    if elided == "qu" {
        return after;
    }
    if !elided.is_empty() {
        return false;
    }
    // the pronouns and adverbs between the subject and its verb
    let (mut i, mut only_verb, mut article, mut person) = (k, false, false, false);
    while i > 0 && !pause[i - 1] {
        let (el, p) = w[i - 1];
        match p {
            "ne" | "se" | "y" => only_verb = true,
            "le" | "la" | "leur" if !only_verb => article = true,
            "les" if !only_verb => only_verb = true,
            "me" | "te" | "lui" | "nous" | "vous" => person = true,
            _ if only_verb && matches!(p, "le" | "la" | "les" | "leur") => {}
            _ if el.is_empty() && (ADVERBS.contains(&p) || p.ends_with("ment") && p.chars().count() > 6) && !MANY.contains(&p) => {}
            _ => break,
        }
        i -= 1;
        if only_verb {
            return true;
        }
    }
    if i == 0 || pause[i - 1] {
        return false;
    }
    let (el, p) = w[i - 1];
    if matches!(p, "ils" | "elles") && !(el == "d") && !(i > 1 && PREPOSITIONS.contains(&w[i - 2].1)) {
        return true;
    }
    if p == "qui" {
        return !(article && NOUNS.contains(&word));
    }
    if article {
        return false;
    }
    if MANY.contains(&p) && !(i > 1 && matches!(w[i - 2].1, "ne" | "pas")) && !(p == "beaucoup" && i > 1 && person) {
        return true;
    }
    // là où résident les gens
    if matches!(p, "où" | "que" | "dont") && after {
        return true;
    }
    // le président, du président, l'ancien président
    if SINGULAR.contains(&p) || PREPOSITIONS.contains(&p) || BEFORE.contains(&p) {
        return false;
    }
    if PLURAL.contains(&p) {
        return true;
    }
    // les femelles gardent et couvent
    if matches!(p, "et" | "ou" | "mais" | "puis") && i > 1 {
        return w[i - 2].1.ends_with("ent") && NOUNS.contains(&word);
    }
    // les pluies de l'hiver influent sur le débit
    let toward = w.get(k + 1).is_some_and(|x| matches!(x.1, "sur" | "vers")) && !pause[k];
    let mut e = i - 1;
    let mut inner = true;
    for _ in 0..4 {
        let Some(f) = phrase(w, pause, e) else { return false };
        if f.plural && (inner || !f.dependent) {
            return true;
        }
        // a masculine adjective after a masculine noun may belong to it
        if inner && !f.feminine && !NOUNS.contains(&word) && !toward && !(after && f.dependent) {
            return false;
        }
        if !f.dependent {
            return false;
        }
        if f.start == 0 || pause[f.start - 1] {
            return after;
        }
        inner = false;
        // past the preposition
        let mut s = f.start;
        if PREPOSITIONS.contains(&w[s - 1].1) {
            s -= 1;
        }
        // près de l'école, autour de
        if s > 0 && matches!(w[s - 1].1, "près" | "autour" | "loin" | "proche" | "hors") {
            s -= 1;
        }
        // au sud du lac émergent deux îles
        if s == 0 || pause[s - 1] {
            return after;
        }
        e = s - 1;
    }
    false
}

/// The phonemes of the -ent words of the sentence by what stands before them.
pub(crate) fn pass(outs: &mut [Out]) {
    if !outs.iter().any(|o| o.src.ends_with("ent")) {
        return;
    }
    let n = outs.len();
    let mut new: Vec<(usize, String)> = Vec::new();
    {
        let w: Vec<(&str, &str)> = outs.iter().map(|o| split(&o.src)).collect();
        let pause: Vec<bool> = outs.iter().map(|o| o.pause_after).collect();
        for k in 0..n {
            let (elided, word) = w[k];
            // Mimi Parent
            if outs[k].cap && k > 0 && !pause[k - 1] {
                continue;
            }
            let Some((noun, third)) = crate::hetero::french_ent(word) else { continue };
            let s = if verb(&w, &pause, k) { third } else { noun };
            // the rules read it so already
            let Some(s) = s else { continue };
            new.push((k, crate::fr::word(&if elided.is_empty() { s.to_string() } else { format!("{elided}'{s}") })));
        }
    }
    for (k, p) in new {
        outs[k].ph = p;
    }
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn noun_or_verb() {
        let g = G2p::new(None);
        let ends = |t: &str, w: &str| {
            let words = g.phonemize_words(t, Lang::Fr);
            words.iter().filter(|x| x.0.to_lowercase().ends_with(w)).map(|x| x.1.contains("ɑ̃") && !x.1.ends_with('t')).collect::<Vec<_>>()
        };
        for (t, w, noun) in [
            ("Les poules du couvent couvent.", "couvent", &[true, false][..]),
            ("Mes parents résident à la campagne.", "résident", &[false]),
            ("Il est résident ici.", "résident", &[true]),
            ("Les gens qui violent la loi sont punis.", "violent", &[false]),
            ("C'est un homme violent.", "violent", &[true]),
            ("Les magasins de la ville ferment à dix-neuf heures.", "ferment", &[false]),
            ("Les portes se ferment.", "ferment", &[false]),
            ("Le Brésil est un pays émergent.", "émergent", &[true]),
            ("De belles voix émergent.", "émergent", &[false]),
            ("Il est très influent.", "influent", &[true]),
            ("Ces problèmes influent sur le projet.", "influent", &[false]),
            ("Les Français élisent leur président.", "président", &[true]),
            ("Dans un pays différent, tout est excellent.", "excellent", &[true]),
            ("Au sud du lac émergent deux îles.", "émergent", &[false]),
            ("Les femelles gardent et couvent les œufs.", "couvent", &[false]),
            ("Le projet des architectes Clément Parent et Henri Parent.", "parent", &[true, true]),
            ("Les gardes de l'ancien président.", "président", &[true]),
            ("Ils excellent en chorale.", "excellent", &[false]),
            ("Beaucoup de Chinois résident en Afrique.", "résident", &[false]),
        ] {
            assert_eq!(ends(t, w), noun, "{t}");
        }
    }
}
