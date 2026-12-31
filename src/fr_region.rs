//! French outside France: Canada (`fr-ca`, the usual speech of Quebec) and Belgium (`fr-be`).
//!
//! Both run the French engine and change the finished sounds. What they write is broad: the diphthongs of Quebec
//! (`fête` as faɪt) and the regional accents of either country are not written.

use std::cell::Cell;

use crate::Lang;

thread_local! {
    static BELGIAN: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` with the number words of the country (Belgium: septante, nonante, but quatre-vingts).
pub(crate) fn with<T>(lang: Lang, f: impl FnOnce() -> T) -> T {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            BELGIAN.set(self.0);
        }
    }
    let _reset = Reset(BELGIAN.replace(lang == Lang::FrBe));
    f()
}

pub(crate) fn is_belgian() -> bool {
    BELGIAN.get()
}

/// The sounds of the country in a French reading, word by word.
pub(crate) fn sounds(ph: &str, lang: Lang) -> String {
    ph.split(' ').map(|w| if lang == Lang::FrBe { belgian(w) } else { quebec(w) }).collect::<Vec<_>>().join(" ")
}

fn is_vowel(c: char) -> bool {
    "aɑeɛəioɔuyøœ".contains(c)
}

/// ɥ before i, written y, is w: huit wˈit, lui lwˈi.
fn belgian(w: &str) -> String {
    let c: Vec<char> = w.chars().collect();
    let before_i = |k: usize| c.get(k + 1) == Some(&'i') || c.get(k + 1) == Some(&'ˈ') && c.get(k + 2) == Some(&'i');
    c.iter().enumerate().map(|(k, &x)| if x == 'y' && before_i(k) { 'w' } else { x }).collect()
}

/// t and d are ʦ and ʣ before i, y and their glides (petit pəʦˈi, dure ʣˈyʁ); i y u are ɪ ʏ ʊ in a last syllable that a
/// consonant closes (vite vˈɪt, jupe ʒˈʏp, toute tˈʊt), but not before the consonants that lengthen, v z ʒ ʁ (dire, juge); â is ɑː.
fn quebec(w: &str) -> String {
    let mut c: Vec<char> = w.replace("aː", "ɑː").chars().collect();
    for k in 0..c.len() {
        let next = c[k + 1..].iter().copied().find(|x| !matches!(x, 'ˈ' | 'ˌ'));
        if matches!(next, Some('i' | 'y' | 'j')) {
            match c[k] {
                't' => c[k] = 'ʦ',
                'd' => c[k] = 'ʣ',
                _ => {}
            }
        }
    }
    let end = c.iter().rposition(|x| x.is_alphabetic()).map_or(0, |k| k + 1);
    if let Some(v) = c[..end].iter().rposition(|&x| is_vowel(x)) {
        let closing = c.get(v + 1).copied().filter(|x| v + 1 < end && x.is_alphabetic());
        if closing.is_some_and(|x| !matches!(x, 'v' | 'z' | 'ʒ' | 'ʁ' | 'ː')) {
            c[v] = match c[v] {
                'i' => 'ɪ',
                'y' => 'ʏ',
                'u' => 'ʊ',
                x => x,
            };
        }
    }
    c.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use crate::{G2p, Lang};

    #[test]
    fn quebec() {
        let g = G2p::new(None);
        for (w, p) in [("petit", "pəʦˈi"), ("tu", "ʦˈy"), ("dire", "ʣˈiʁ"), ("vite", "vˈɪt"), ("riche", "ʁˈɪʃ"), ("livre", "lˈivʁ"), ("juge", "ʒˈyʒ"), ("ministre", "minˈɪstʁ"), ("jupe", "ʒˈʏp"), ("toute", "tˈʊt"), ("pâte", "pˈɑːt"), ("tiens", "ʦjˈɛ̃"), ("rue", "ʁˈy")] {
            assert_eq!(g.phonemize(w, Lang::FrCa), p, "{w}");
        }
        assert_eq!(g.phonemize("70 91", Lang::FrCa), g.phonemize("soixante-dix quatre-vingt-onze", Lang::FrCa));
    }

    #[test]
    fn belgian() {
        let g = G2p::new(None);
        for (w, p) in [("huit", "wˈit"), ("nuit", "nwˈi"), ("tuer", "tyˈe"), ("petit", "pətˈi")] {
            assert_eq!(g.phonemize(w, Lang::FrBe), p, "{w}");
        }
        assert_eq!(g.phonemize("75", Lang::FrBe), g.phonemize("septante-cinq", Lang::FrBe));
        assert_eq!(g.phonemize("91", Lang::FrBe), g.phonemize("nonante-et-un", Lang::FrBe));
        assert_eq!(g.phonemize("1979 95", Lang::FrBe), "mil nœfsɑ̃ sɛptɑ̃tnˈœf nɔnɑ̃tsˈɛ̃k");
        assert_eq!(g.phonemize("80", Lang::FrBe), g.phonemize("quatre-vingts", Lang::FrBe));
        assert_eq!(g.phonemize("75", Lang::Fr), g.phonemize("soixante-quinze", Lang::Fr));
    }
}
