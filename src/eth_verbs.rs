//! Long consonants of Amharic and Tigrinya verbs, which the script does not write.
//!
//! An Ethiopic letter is a consonant and a vowel in one sign, so the root of a verb is not visible in the letters.
//! Every letter is split into the two (the decomposition of FIDEL), and what is left when affixes and vowels are taken off is the root (the reductions of
//! SPLINTER). A verb belongs to one of a few types, and the type decides which radical is long in which form (`ይሰብራል` *yɨsäbral*, `ይፈልጋል` *yɨfällɨgal*).
//! The type is not written in these forms either, but others of the same root show it (`መስበር` against `መፈለግ`; Tigrinya `ይሰብር` against `ይብድል`). `am_verbs.tsv` and
//! `ti_verbs.tsv` hold the roots by type and the forms as templates.
//!
//! Lines of a table: `P` a set of prefixes, `E` a set of endings `vowel:letters` (`_` no vowel, `w` labialized, `!` after a long letter), `S` what may
//! follow an ending, `L` a vowel and the endings
//! whose first letter is long after it, `X` words that only look like a verb form, `T` a template (name, types, prefix set, slots, endings), `R` the roots of one type, or of two when both verbs exist
//! (`ሓለፈ` *passed* with `ይሓልፍ`, `ሓለ፟ፈ` *exceeded* with `ይሕልፍ`). A slot is a letter or
//! a radical with its vowel, `!` marks it long. `-` is the empty string.

use std::collections::{HashMap, HashSet};

/// (consonant, labialized, vowel) of a letter, the first order as `ə`.
type Seg = (&'static str, bool, &'static str);

enum Slot {
    Letter(char),
    Radical { r: usize, vowel: String, long: bool },
}

struct Template {
    types: String,
    prefixes: usize,
    slots: Vec<Slot>,
    endings: usize,
}

pub struct EthVerbs {
    prefixes: Vec<Vec<Vec<char>>>,
    /// (vowel, labialized, letters after it, `true` for a long one)
    endings: Vec<Vec<(String, bool, String, Vec<bool>)>>,
    after: HashSet<String>,
    not_verbs: HashSet<&'static str>,
    /// endings whose first letter is long after this vowel
    long_after: (&'static str, Vec<Vec<char>>),
    templates: Vec<Template>,
    roots: HashMap<Vec<&'static str>, &'static str>,
    decode: fn(char) -> Option<Seg>,
    /// consonants after which `a` is written for `ə`
    gutturals: &'static [&'static str],
    /// letters that write a fricative (Tigrinya `ኸ ቐ`), which is never long
    fricative: fn(char) -> bool,
}

fn plain(s: &str) -> &str {
    if s == "-" { "" } else { s }
}

impl EthVerbs {
    fn parse(t: &'static str, decode: fn(char) -> Option<Seg>, gutturals: &'static [&'static str], fricative: fn(char) -> bool) -> Self {
        let mut v = EthVerbs { prefixes: Vec::new(), endings: Vec::new(), after: HashSet::new(), not_verbs: HashSet::new(), long_after: ("", Vec::new()), templates: Vec::new(), roots: HashMap::new(), decode, gutturals, fricative };
        let (mut pn, mut en) = (Vec::new(), Vec::new());
        for l in t.lines() {
            let a: Vec<&'static str> = l.split('\t').collect();
            match a[..] {
                ["P", name, list] => {
                    pn.push(name);
                    v.prefixes.push(list.split(' ').map(|p| plain(p).chars().collect()).collect());
                }
                ["E", name, list] => {
                    en.push(name);
                    v.endings.push(
                        list.split(' ')
                            .filter_map(|e| {
                                let (x, tail) = e.split_once(':')?;
                                let vowel = x.trim_start_matches('w');
                                let mut long = Vec::new();
                                for c in tail.chars() {
                                    match c {
                                        '!' => *long.last_mut()? = true,
                                        _ => long.push(false),
                                    }
                                }
                                Some((if vowel == "_" { "" } else { vowel }.to_string(), x.starts_with('w'), tail.replace('!', ""), long))
                            })
                            .collect(),
                    );
                }
                ["S", list] => v.after = list.split(' ').map(|s| plain(s).to_string()).collect(),
                ["L", vowel, list] => v.long_after = (vowel, list.split(' ').map(|s| s.chars().collect()).collect()),
                ["X", list] => v.not_verbs = list.split(' ').collect(),
                ["T", _, types, p, slots, e] => {
                    let slots = slots
                        .split(' ')
                        .filter_map(|s| {
                            let c = s.chars().next()?;
                            Some(match c.to_digit(10) {
                                Some(d) => {
                                    let x = s[1..].trim_end_matches('!');
                                    Slot::Radical { r: d as usize - 1, vowel: if x == "_" { "" } else { x }.to_string(), long: s.ends_with('!') }
                                }
                                None => Slot::Letter(c),
                            })
                        })
                        .collect();
                    if let (Some(prefixes), Some(endings)) = (pn.iter().position(|x| *x == p), en.iter().position(|x| *x == e)) {
                        v.templates.push(Template { types: types.to_string(), prefixes, slots, endings });
                    }
                }
                ["R", ty, list] => {
                    for r in list.split(' ') {
                        v.roots.insert(r.split('.').collect(), ty);
                    }
                }
                _ => {}
            }
        }
        v
    }

    /// The Amharic table.
    pub fn amharic() -> &'static Self {
        static V: std::sync::OnceLock<EthVerbs> = std::sync::OnceLock::new();
        V.get_or_init(|| Self::parse(include_str!("am_verbs.tsv"), |c| crate::am::fidel(c).map(base), &[], |_| false))
    }

    /// The Tigrinya table. `ኸ ቐ` are `k kʼ` after a vowel: the root has the stop.
    pub fn tigrinya() -> &'static Self {
        static V: std::sync::OnceLock<EthVerbs> = std::sync::OnceLock::new();
        V.get_or_init(|| {
            Self::parse(
                include_str!("ti_verbs.tsv"),
                |c| {
                    let (c, lab, v) = base(crate::ti::fidel(c)?);
                    let c = match c {
                        "x" => "k",
                        "xʼ" => "kʼ",
                        _ => c,
                    };
                    Some((c, lab, if v == "ɐ" { "ə" } else { v }))
                },
                &["h", "ħ", "ʔ", "ʕ"],
                |c| crate::ti::fidel(c).is_some_and(|s| s.0.starts_with("x")),
            )
        })
    }

    fn vowel(&self, s: Seg, want: &str) -> bool {
        s.2 == want || (want == "ə" && s.2 == "a" && self.gutturals.contains(&s.0))
    }

    /// One flag per letter of a word (homophone letters folded for Amharic), `true` for a long consonant: a letter is marked when every
    /// reading of the word marks it. `None` when the word is no form of a listed verb.
    pub fn marks(&self, w: &[char]) -> Option<Vec<bool>> {
        if !(2..=24).contains(&w.len()) || self.not_verbs.contains(w.iter().collect::<String>().as_str()) {
            return None;
        }
        let l: Vec<Seg> = w.iter().map(|&c| (self.decode)(c)).collect::<Option<_>>()?;
        // lengths of the prefixes the word starts with, per set
        // (a bit for each length: the order does not matter)
        let pre: Vec<u32> = self.prefixes.iter().map(|s| s.iter().filter(|p| w.starts_with(p)).fold(0, |m, p| m | 1 << p.len())).collect();
        let mut all: Option<Vec<bool>> = None;
        let mut stem_end = 0;
        for t in &self.templates {
            for o in (0..w.len()).filter(|o| pre[t.prefixes] >> o & 1 == 1) {
                if let Some(m) = self.fit(t, w, &l, o) {
                    stem_end = stem_end.max(o + t.slots.len());
                    match &mut all {
                        None => all = Some(m),
                        Some(a) => a.iter_mut().zip(m).for_each(|(x, y)| *x &= y),
                    }
                }
            }
        }
        if let Some(a) = &mut all {
            for i in stem_end..w.len() {
                a[i] |= self.vowel(l[i - 1], self.long_after.0) && self.long_after.1.iter().any(|e| w[i..].starts_with(e));
            }
        }
        all
    }

    /// The marks of template `t` with a prefix of `o` letters, when the word fits it.
    fn fit(&self, t: &Template, w: &[char], l: &[Seg], o: usize) -> Option<Vec<bool>> {
        let k = t.slots.len();
        if w.len() < o + k {
            return None;
        }
        let mut got = [""; 4];
        let mut n = 0;
        for (i, s) in t.slots.iter().enumerate() {
            let x = l[o + i];
            match s {
                // `ት` before an ending takes the vowel of the ending (መርቶ)
                Slot::Letter('ት') if x.0 == "t" && !x.1 => {}
                Slot::Letter(c) if *c != 'ት' && w[o + i] == *c => {}
                Slot::Letter(_) => return None,
                Slot::Radical { r, vowel, long } => {
                    if *long && (self.fricative)(w[o + i]) || i + 1 < k && (x.1 || !self.vowel(x, vowel)) || !got[*r].is_empty() && got[*r] != x.0 {
                        return None;
                    }
                    got[*r] = x.0;
                    n = n.max(r + 1);
                }
            }
        }
        let last = l[o + k - 1];
        let rest: String = w[o + k..].iter().collect();
        // letters of the ending that are long in every way to split it off
        let mut tails: Option<Vec<bool>> = None;
        for (v, lab, tail, long) in &self.endings[t.endings] {
            if last.1 == *lab && self.vowel(last, v) && rest.strip_prefix(tail.as_str()).is_some_and(|r| self.after.contains(r)) {
                let at = |i: usize| long.get(i).copied().unwrap_or(false);
                match &mut tails {
                    None => tails = Some((0..w.len() - o - k).map(at).collect()),
                    Some(x) => x.iter_mut().enumerate().for_each(|(i, y)| *y &= at(i)),
                }
            }
        }
        let tails = tails?;
        if !self.roots.get(&got[..n]).is_some_and(|ty| ty.chars().any(|c| t.types.contains(c))) {
            return None;
        }
        let mut m = vec![false; w.len()];
        for (i, s) in t.slots.iter().enumerate() {
            m[o + i] = matches!(s, Slot::Radical { long: true, .. });
        }
        m[o + k..].copy_from_slice(&tails);
        Some(m)
    }
}

/// The labialization of a letter as a flag of its own.
fn base((c, lab, v): Seg) -> Seg {
    (c.trim_end_matches('ʷ'), lab || c.ends_with('ʷ'), v)
}
