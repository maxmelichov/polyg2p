//! The first look at a Russian word that only its sentence decides (a stress homograph, е or ё). A small encoder over the ten words
//! on each side repeats what the large context model (`ru-ctx.g2p`) says there, at about a hundredth of its cost, and knows how far
//! it can be trusted: where a wrong answer is not unlikely enough it gives none, and the large model is asked.
//! Trained by `tools/train_ru_glance.py`, which has the same functions `slot`, `traits` and `span`.
use crate::tagger::{Bag, Encoder, Lin, Rows, load_g2pt};
use std::collections::HashMap;
use std::io;

#[derive(serde::Deserialize)]
struct Header {
    config: Cfg,
    /// The log odds of a wrong answer are `base` + what is added for the word and for the length of the sentence - `slope` * lead.
    slope: f32,
    base: f32,
    /// by length of the sentence (`span`)
    spans: [f32; SPANS],
    /// by word, with `:s` for a stress and `:y` for е or ё
    words: HashMap<String, f32>,
    /// of a word that is not in `words`
    other: f32,
    /// Words the large model reads one way, whatever the sentence: the place of the stress, or 0 for е and 1 for ё.
    always: HashMap<String, usize>,
    /// An answer is given when the odds against a wrong one are at least this (their logarithm), by length of the sentence.
    cuts: [f32; SPANS],
}

#[derive(serde::Deserialize)]
struct Cfg {
    d: usize,
    heads: usize,
    layers: usize,
    ff: usize,
    /// words seen on each side
    reach: usize,
}

pub struct Glance {
    h: Header,
    /// words, and what is seen of them besides (endings, beginnings), by hash
    word: Rows,
    part: Rows,
    up: Lin,
    /// by distance from the word asked for
    place: Vec<f32>,
    enc: Encoder,
    down: Lin,
    /// answers: a word or an ending with the place of the stress, by hash
    form: Rows,
    bias: Vec<f32>,
}

const SPANS: usize = 8;

/// Class of a sentence by its number of words and marks.
fn span(words: usize) -> usize {
    [6, 8, 11, 15, 20, 28, 40].iter().filter(|&&n| words > n).count()
}

/// The sentence of word `i`, in a text of more than `WHOLE` words and marks; a shorter text is one piece. As where the large model
/// cuts (`TaggerCtx::window`), a full stop behind a word of one to three letters is no end (А. С. Пушкин, ул. Мира).
fn piece(words: &[String], i: usize) -> std::ops::Range<usize> {
    const WHOLE: usize = 20;
    let ends = |k: usize| match words[k].chars().next() {
        Some('.') => k > 0 && words[k - 1].chars().count() > 3,
        c => matches!(c, Some('!' | '?' | '…')),
    };
    if words.len() <= WHOLE {
        return 0..words.len();
    }
    // (no further than tells: the longest class of `span` begins at 41, and time must not grow with the square of the text)
    let (first, last) = (i.saturating_sub(41), words.len().min(i + 42));
    (first..i).rfind(|&k| ends(k)).map_or(first, |k| k + 1)..(i..last).find(|&k| ends(k)).map_or(last, |k| k + 1)
}

/// The row of `s` in a table of `rows` (a power of two). `kind` keeps equal strings of different sorts apart.
fn slot(kind: u8, s: &str, rows: usize) -> usize {
    let h = std::iter::once(kind).chain(s.bytes()).fold(0xCBF2_9CE4_8422_2325, |h: u64, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3));
    (h.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - rows.trailing_zeros())) as usize
}

/// The name of a question in the header.
fn key(word: &str, forms: &[String]) -> String {
    format!("{word}:{}", if forms.is_empty() { 'y' } else { 's' })
}

/// The number of letters before the stressed vowel of a '+'-form.
fn stressed(form: &str) -> Option<usize> {
    form.chars().position(|c| c == '+')
}

/// The last `n` letters.
fn tail(s: &str, n: usize) -> &str {
    s.char_indices().rev().nth(n - 1).map_or(s, |(k, _)| &s[k..])
}

/// What is seen of a word besides itself: its last three and two letters and its first four.
fn traits(w: &str) -> [(u8, &str); 3] {
    [(1, tail(w, 3)), (2, tail(w, 2)), (3, w.char_indices().nth(4).map_or(w, |(k, _)| &w[..k]))]
}

impl Glance {
    pub fn from_bytes(bytes: &[u8]) -> io::Result<Glance> {
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, m.to_string());
        let (h, mut bag): (_, Bag) = load_g2pt(bytes)?;
        let h: Header = serde_json::from_value(h).map_err(|e| bad(&e.to_string()))?;
        let c = &h.config;
        if c.heads == 0 || !c.d.is_multiple_of(c.heads) {
            return Err(bad("bad config"));
        }
        let enc = Encoder::from_bag(&mut bag, c.d, c.heads, c.layers, c.ff)?;
        let g = Glance {
            word: bag.rows("word.weight")?,
            part: bag.rows("part.weight")?,
            up: bag.lin("up")?,
            place: bag.tensor("place.weight")?,
            enc,
            down: bag.lin("down")?,
            form: bag.rows("form.weight")?,
            bias: bag.tensor("bias.weight")?,
            h,
        };
        let (d, e) = (g.h.config.d, g.word.dims().1);
        let table = |r: &Rows| r.dims().1 == e && r.dims().0.is_power_of_two();
        let ok = g.enc.fits(1, g.h.config.ff)
            && [&g.word, &g.part, &g.form].into_iter().all(table)
            && (g.up.dims(), g.down.dims()) == ((e, d), (d, e))
            && g.place.len() == (2 * g.h.config.reach + 1) * d
            && g.bias.len() == g.form.dims().0;
        if ok { Ok(g) } else { Err(bad("tensors of the wrong size")) }
    }

    /// The answer about word `i`, a number of `forms` (the word with '+' before the stressed vowel) or, without forms, 0 for е and 1
    /// for ё; `None`: not sure.
    pub fn answer(&self, words: &[String], i: usize, forms: &[String]) -> Option<usize> {
        if forms.len() == 1 {
            return Some(0);
        }
        if let Some(&p) = self.h.always.get(&key(&words[i], forms)) {
            return if forms.is_empty() { Some(p) } else { forms.iter().position(|f| stressed(f) == Some(p)) };
        }
        let n = span(piece(words, i).len());
        self.look(words, i, forms).filter(|&(_, odds)| odds >= self.h.cuts[n]).map(|(k, _)| k)
    }

    /// The best answer and the logarithm of the odds that the large model gives it too.
    pub fn look(&self, words: &[String], i: usize, forms: &[String]) -> Option<(usize, f32)> {
        let p = piece(words, i);
        let (words, i) = (&words[p.clone()], i - p.start);
        let (k, lead) = self.lead(words, i, forms)?;
        let word = self.h.words.get(&key(&words[i], forms)).unwrap_or(&self.h.other);
        Some((k, self.h.slope * lead - self.h.base - self.h.spans[span(words.len())] - word))
    }

    /// The best answer and how far it leads.
    fn lead(&self, words: &[String], i: usize, forms: &[String]) -> Option<(usize, f32)> {
        let (d, e, reach) = (self.h.config.d, self.word.dims().1, self.h.config.reach);
        let from = i.saturating_sub(reach);
        let seen = &words[from..words.len().min(i + reach + 1)];
        let (mut x, mut row) = (vec![0.0; seen.len() * e], vec![0.0; e]);
        for (w, x) in seen.iter().zip(x.chunks_exact_mut(e)) {
            self.word.read(slot(0, w, self.word.dims().0), x);
            for (kind, s) in traits(w) {
                self.part.read(slot(kind, s, self.part.dims().0), &mut row);
                x.iter_mut().zip(&row).for_each(|(x, r)| *x += r);
            }
        }
        let mut h = vec![0.0; seen.len() * d];
        self.up.apply(&x, seen.len(), &mut h);
        h.iter_mut().zip(&self.place[(from + reach - i) * d..]).for_each(|(h, p)| *h += p);
        let h = self.enc.run_at(h, seen.len(), None, Some(&[i - from]));
        let mut z = vec![0.0; e];
        self.down.apply(&h, 1, &mut z);
        // every answer by the word and by its ending (руки, ноги: one pattern)
        let (word, n) = (&words[i], words[i].chars().count());
        let mut score = |place: usize, from_end: usize| -> f32 {
            [(4, format!("{word}{place}")), (5, format!("{}{from_end}", tail(word, 3)))]
                .into_iter()
                .map(|(kind, s)| {
                    let k = slot(kind, &s, self.form.dims().0);
                    self.form.read(k, &mut row);
                    self.bias[k] + z.iter().zip(&row).map(|(z, r)| z * r).sum::<f32>()
                })
                .sum()
        };
        let scores: Vec<f32> = if forms.is_empty() {
            vec![score(100, 100), score(101, 101)]
        } else {
            forms.iter().map(|f| stressed(f).map(|p| score(p, n.saturating_sub(p)))).collect::<Option<_>>()?
        };
        let best = (0..scores.len()).max_by(|&a, &b| scores[a].total_cmp(&scores[b]))?;
        let second = (0..scores.len()).filter(|&k| k != best).map(|k| scores[k]).max_by(f32::total_cmp)?;
        Some((best, scores[best] - second))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<String> {
        s.split(' ').map(str::to_string).collect()
    }

    #[test]
    fn pieces_of_a_text() {
        let long = words("он пришёл домой , сел за стол и стал ждать письма . к вечеру приехал а . с . петров ! все были рады");
        let of = |w: &str| {
            let i = long.iter().position(|x| x == w).unwrap();
            long[piece(&long, i)].join(" ")
        };
        assert_eq!(of("сел"), "он пришёл домой , сел за стол и стал ждать письма .");
        assert_eq!(of("вечеру"), "к вечеру приехал а . с . петров !");
        assert_eq!(of("!"), "к вечеру приехал а . с . петров !");
        assert_eq!(of("рады"), "все были рады");
        let short = words("да . все дома ?");
        assert_eq!(piece(&short, 2), 0..5);
    }

    #[test]
    fn sure_and_not_sure() {
        let g = Glance::from_bytes(crate::ru::RU_GLANCE).unwrap();
        let ask = |s: &str, w: &str, forms: &[&str]| {
            let words = words(s);
            let forms: Vec<String> = forms.iter().map(|f| f.to_string()).collect();
            g.answer(&words, words.iter().position(|x| x == w).unwrap(), &forms)
        };
        assert_eq!(ask("том выбежал из дома .", "дома", &["д+ома", "дом+а"]), Some(0));
        assert_eq!(ask("все эти дома построены недавно .", "дома", &["д+ома", "дом+а"]), Some(1));
        assert_eq!(ask("до меня никому нет дела .", "дела", &["д+ела", "дел+а"]), Some(0));
        assert_eq!(ask("том отложил все дела .", "дела", &["д+ела", "дел+а"]), Some(1));
        assert_eq!(ask("все эти люди живут в городе .", "все", &[]), Some(0));
        assert_eq!(ask("вот и все , что я знаю .", "все", &[]), Some(1));
        // one form: nothing to ask
        assert_eq!(ask("он ушёл .", "ушёл", &["ушёл"]), Some(0));
        // the large model is in doubt here too
        assert_eq!(ask("дома стоят близко друг к другу .", "дома", &["д+ома", "дом+а"]), None);
        assert_eq!(ask("мне неважно , сколько она стоит .", "стоит", &["ст+оит", "сто+ит"]), None);
    }

    #[test]
    fn a_broken_file_is_an_error() {
        let whole = crate::ru::RU_GLANCE;
        assert!(Glance::from_bytes(whole).is_ok());
        for n in [0, 7, 100, whole.len() / 2, whole.len() - 1] {
            assert!(Glance::from_bytes(&whole[..n]).is_err(), "{n}");
        }
    }
}
