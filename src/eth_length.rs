//! Long consonants of Amharic and Tigrinya words as they are spoken. The script does not write them; `data/am_heard.tsv` and `data/ti_heard.tsv`
//! have the words in which three or more recordings decide, and a small net (`am_length.bin`, `ti_length.bin`) reads the letters of the other
//! words. Both only add to what the rules of `am.rs` and `ti.rs` mark. NOTICE names the recordings.
//!
//! The net looks at a letter and five letters on either side. Every place has a row of 128 numbers for each consonant and for each vowel;
//! their sum goes through two small layers. So a letter costs 22 table rows and one 24 x 128 product, and there is nothing to run through
//! the word. The sums are whole numbers and the products are added up in one order: the result is the same on every machine.

use std::collections::HashMap;
use std::sync::OnceLock;

const FIRST: u32 = 0x1200;
const LETTERS: usize = 0x158;
const INNER: usize = 24;

struct Net {
    side: usize,
    consonants: usize,
    vowels: usize,
    width: usize,
    scale: f32,
    limit: f32,
    /// consonant and vowel of every letter, 255 for a letter the net does not read (p v ʒ, of foreign words) and for no letter
    letters: &'static [u8],
    c: &'static [u8],
    v: &'static [u8],
    b: Vec<f32>,
    /// the second layer, a row of `INNER` weights for each of its inputs
    a: Vec<[f32; INNER]>,
    ab: Vec<f32>,
    o: Vec<f32>,
    ob: f32,
}

impl Net {
    fn parse(t: &'static [u8]) -> Net {
        let f = |i: usize| f32::from_le_bytes([t[i], t[i + 1], t[i + 2], t[i + 3]]);
        assert_eq!(&t[..4], b"PGAL");
        let (side, consonants, vowels, inner) = (t[4] as usize, t[5] as usize, t[6] as usize, t[7] as usize);
        let width = u16::from_le_bytes([t[8], t[9]]) as usize;
        let places = 2 * side + 1;
        let mut at = 20;
        let mut bytes = |n: usize| {
            at += n;
            &t[at - n..at]
        };
        let letters = bytes(2 * LETTERS);
        let c = bytes(places * consonants * width);
        let v = bytes(places * vowels * width);
        let mut floats = |n: usize| bytes(4 * n).chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect::<Vec<f32>>();
        let (b, a, ab, o, ob) = (floats(width), floats(inner * width), floats(inner), floats(inner), floats(1));
        assert_eq!(inner, INNER);
        let a = (0..width).map(|i| std::array::from_fn(|k| a[k * width + i])).collect();
        Net { side, consonants, vowels, width, scale: f(12), limit: f(16), letters, c, v, b, a, ab, o, ob: ob[0] }
    }

    /// A score for every letter, above `limit` for a long one; nothing for a word with a letter the net does not read.
    fn scores(&self, w: &[char]) -> Option<Vec<f32>> {
        let letter = |c: char| {
            let i = (c as u32).checked_sub(FIRST).map(|i| i as usize).filter(|&i| i < LETTERS)?;
            (self.letters[2 * i] != 255).then(|| (self.letters[2 * i] as usize, self.letters[2 * i + 1] as usize))
        };
        let inside: Vec<(usize, usize)> = w.iter().map(|&c| letter(c)).collect::<Option<_>>()?;
        let (n, k) = (w.len(), self.side);
        let mut sum = vec![0i16; self.width];
        let mut used = vec![(0f32, 0usize); self.width + 1];
        let out = (0..n).map(|i| {
            sum.fill(0);
            for p in 0..=2 * k {
                let (c, v) = match (i + p).checked_sub(k) {
                    None => (self.consonants - 2, 0),
                    Some(j) => inside.get(j).copied().unwrap_or((self.consonants - 1, 0)),
                };
                let (c, v) = ((p * self.consonants + c) * self.width, (p * self.vowels + v) * self.width);
                // 22 numbers of 8 bits fit in 16
                for ((s, &x), &y) in sum.iter_mut().zip(&self.c[c..c + self.width]).zip(&self.v[v..v + self.width]) {
                    *s += x as i8 as i16 + y as i8 as i16;
                }
            }
            // half of the inputs are cut off at 0: first which ones are not, as a wrong guess costs more than the product
            let mut n = 0;
            for ((&s, &b), i) in sum.iter().zip(&self.b).zip(0..) {
                used[n] = (s as f32 * self.scale + b, i);
                n += usize::from(used[n].0 > 0.0);
            }
            let mut h = [0f32; INNER];
            for &(x, i) in &used[..n] {
                for (h, &w) in h.iter_mut().zip(&self.a[i]) {
                    *h += x * w;
                }
            }
            h.iter().zip(&self.ab).zip(&self.o).fold(self.ob, |z, ((&h, &b), &o)| z + (h + b).max(0.0) * o)
        });
        Some(out.collect())
    }
}

/// What was heard in one language: the listed words, and the net for the others.
struct Heard {
    words: HashMap<String, Vec<bool>>,
    net: Net,
}

impl Heard {
    fn new(words: &str, net: &'static [u8]) -> Heard {
        let word = |l: &str| {
            let (mut w, mut long) = (String::new(), Vec::new());
            for c in l.chars() {
                if c == '\u{135F}' {
                    *long.last_mut()? = true;
                } else {
                    w.push(c);
                    long.push(false);
                }
            }
            Some((w, long))
        };
        Heard { words: words.lines().filter(|l| !l.starts_with('#')).filter_map(word).collect(), net: Net::parse(net) }
    }
}

fn amharic() -> &'static Heard {
    static H: OnceLock<Heard> = OnceLock::new();
    H.get_or_init(|| Heard::new(include_str!("../data/am_heard.tsv"), include_bytes!("../data/am_length.bin")))
}

/// Letters that sound long in the recordings and are not: n and d of `እንደ` *ɨndə* "as, that" and its forms (እንዲሄድ, በእንዳለ), and the ejective of `ሰጥቶ` *sətʼto*,
/// `ወጥቶ` *wətʼto* before t.
fn short(l: &[char], i: usize) -> bool {
    let and = |k: usize| l.get(k) == Some(&'እ') && l.get(k + 1) == Some(&'ን') && l.get(k + 2).is_some_and(|c| ('ደ'..='ዶ').contains(c)) && (1..3).contains(&(i.wrapping_sub(k)));
    and(0) || and(1) || and(2) || i > 0 && l[i] == 'ጥ' && matches!(l[i - 1], 'ሰ' | 'ወ') && l.get(i + 1).is_some_and(|c| ('ተ'..='ቷ').contains(c))
}

/// b d g ʤ next to n or m without a vowel between them, and that n or m: the recordings do not tell their lengths apart.
fn beside_nasal(l: &[char], i: usize) -> bool {
    let nasal = |c: Option<&char>| matches!(c, Some('ን' | 'ም'));
    let stop = |c: Option<&char>| c.is_some_and(|c| matches!(c, 'በ'..='ቧ' | 'ደ'..='ዷ' | 'ጀ'..='ጇ' | 'ገ'..='ጓ'));
    stop(l.get(i)) && i > 0 && nasal(l.get(i - 1)) || nasal(l.get(i)) && stop(l.get(i + 1))
}

/// Sets the letters of an Amharic word (folded, [`crate::am::fold`]) that are long in speech.
pub fn mark_amharic(w: &str, letters: &[char], long: &mut [bool]) {
    let n = letters.len();
    if n < 2 || n != long.len() {
        return;
    }
    let Heard { words, net } = amharic();
    if let Some(h) = words.get(w).cloned().or_else(|| crate::am::with_affixes(words, w)) {
        long.iter_mut().zip(h).enumerate().for_each(|(i, (x, h))| *x |= h && !short(letters, i));
        return;
    }
    for (i, z) in net.scores(letters).into_iter().flatten().enumerate() {
        // not the last consonant of a word: its length is not heard well enough
        let last = i + 1 == n && crate::am::fidel(letters[i]).is_none_or(|f| f.2.is_empty());
        long[i] |= i > 0 && !last && z > net.limit && !short(letters, i) && !beside_nasal(letters, i);
    }
}

/// The two ways to write s, sʼ and h are one in `data/ti_heard.tsv`.
fn fold_tigrinya(c: char) -> char {
    let row = match c as u32 & !7 {
        0x1220 => 0x1230,
        0x1340 => 0x1338,
        0x1280 => 0x1200,
        r => r,
    };
    char::from_u32(row | c as u32 & 7).unwrap_or(c)
}

/// Sets the letters of a Tigrinya word that are long in speech. `may` says which letters can be long at all; the net is not asked about a verb whose pattern is known.
pub fn mark_tigrinya(letters: &[char], is_verb: bool, may: impl Fn(usize) -> bool, long: &mut [bool]) {
    let n = letters.len();
    if n < 2 || n != long.len() {
        return;
    }
    let Heard { words, net } = tigrinya();
    // a consonant written twice (ምትሕግጋዝ, ዝርርብ) sounds long, and the script says so already
    let twice = |i: usize| [i.wrapping_sub(1), i + 1].iter().any(|&k| letters.get(k).is_some_and(|&c| c as u32 & !7 == letters[i] as u32 & !7));
    let may = |i: usize| may(i) && !twice(i);
    let l: Vec<char> = letters.iter().map(|&c| fold_tigrinya(c)).collect();
    let find = |from: usize, to: usize| words.get(&l[from..to].iter().collect::<String>()).map(|h| (from, h));
    // the word, or the word without ን ብ "for, in" before it or ን ና "and" behind it
    let (front, back) = (n > 3 && matches!(l[0], 'ን' | 'ብ'), n > 3 && matches!(l[n - 1], 'ን' | 'ና'));
    let h = find(0, n).or_else(|| back.then(|| find(0, n - 1)).flatten()).or_else(|| front.then(|| find(1, n)).flatten());
    if let Some((from, h)) = h {
        h.iter().enumerate().for_each(|(i, &h)| long[from + i] |= h && from + i > 0 && may(from + i));
        return;
    }
    if is_verb {
        return;
    }
    for (i, z) in net.scores(&l).into_iter().flatten().enumerate() {
        // not the last consonant of a word: its length is not heard well enough
        let last = i + 1 == n && letters[i] as u32 % 8 == 5;
        long[i] |= i > 0 && !last && z > net.limit && may(i);
    }
}

fn tigrinya() -> &'static Heard {
    static H: OnceLock<Heard> = OnceLock::new();
    H.get_or_init(|| Heard::new(include_str!("../data/ti_heard.tsv"), include_bytes!("../data/ti_length.bin")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nets_give_the_scores_of_the_tool_that_wrote_them() {
        for (net, scores) in [(&amharic().net, include_str!("../tests/am_length_scores.tsv")), (&tigrinya().net, include_str!("../tests/ti_length_scores.tsv"))] {
            for l in scores.lines().filter(|l| !l.starts_with('#')) {
                let (w, s) = l.split_once('\t').unwrap();
                let got = net.scores(&w.chars().collect::<Vec<_>>()).unwrap();
                for (g, s) in got.iter().zip(s.split(' ')) {
                    assert!((g - s.parse::<f32>().unwrap()).abs() < 2e-3, "{l} {got:?}");
                }
            }
        }
    }

    #[test]
    fn what_only_sounds_long_is_not_marked() {
        let g = crate::G2p::new(None);
        for (w, p) in [("እንደ", "ɨndə"), ("እንዲሄድ", "ɨndihed"), ("ሰጥቶ", "sətʼto"), ("ድንበር", "dɨnbər"), ("መረጃ", "mərːəʤa"), ("በመረጃ", "bəmərːəʤa")] {
            assert_eq!(g.phonemize(w, crate::Lang::Am), p, "{w}");
        }
    }

    #[test]
    fn a_word_heard_keeps_its_reading() {
        assert!(amharic().words.len() > 1000);
        for (w, h) in &amharic().words {
            let l: Vec<char> = crate::chars::vec(w);
            let mut f = vec![false; l.len()];
            mark_amharic(w, &l, &mut f);
            assert_eq!(&f, h, "{w}");
        }
    }
}
