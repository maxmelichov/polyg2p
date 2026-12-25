//! Passages of English inside a text of another language in the Latin script (`Dan aku bilang, I don't know what you mean.`): they are
//! found by words that only English has and read by the English engine. A single English word stays with the language.

/// Words that no other language of the Latin script writes, or hardly: two of them make a passage English.
fn is_strong(w: &str) -> bool {
    let mut b = [0; 10];
    let Some(b) = b.get_mut(..w.len()) else { return false };
    b.copy_from_slice(w.as_bytes());
    b.make_ascii_lowercase();
    matches!(
        &*b,
        b"the" | b"this" | b"that" | b"what" | b"with" | b"you" | b"your" | b"they" | b"their" | b"them" | b"there" | b"would" | b"could" | b"should"
            | b"which" | b"because" | b"know" | b"think" | b"about" | b"from" | b"when" | b"where" | b"how" | b"were" | b"our" | b"these" | b"those"
            | b"through" | b"while" | b"everything" | b"something" | b"anything" | b"people" | b"really" | b"going" | b"it's" | b"that's" | b"what's"
            | b"he's" | b"she's" | b"there's" | b"here's" | b"let's"
    )
}
/// Short words that may stand in an English passage and prove nothing (is, in, of are words of many languages).
const SHORT: &str = " a i is it in of to on we he my me do so no go if or as at be by an am up us and but for not all can one out get has had \
    him his her its new now old see two who did say she too any may day use man big why yes are was let lot got own way will ";
/// Everyday words of the other languages that an English lexicon has too, as names and rare words.
const NATIVE: &str = " und ist das dem ein het van och gick ging jag hon hun haft med nagy magyar yang dat moet hoe jest nam ani sai sempre lui lei mai sono moi \
    des une est dans duda que dos nos mas ada kali tanya var meg mange ";

struct Word {
    start: usize,
    end: usize,
    english: bool,
    strong: bool,
}

/// The words of `text`; `known` tells those of the English lexicon.
fn words(text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find(char::is_alphabetic).map(|i| from + i) {
        let rest = &text[start..];
        let w = rest[..rest.find(|c: char| !c.is_alphabetic() && !matches!(c, '\'' | '’')).unwrap_or(rest.len())].trim_end_matches(['\'', '’']);
        let end = start + w.len();
        let w = w.to_lowercase().replace('’', "'");
        let strong = is_strong(&w) || ["n't", "'re", "'ve", "'ll", "'m"].iter().any(|e| w.len() > e.len() && w.ends_with(e));
        let english = strong || SHORT.contains(&format!(" {w} ")) || w.is_ascii() && w.len() >= 3 && !NATIVE.contains(&format!(" {w} ")) && known(w.strip_suffix("'s").unwrap_or(&w));
        out.push(Word { start, end, english, strong });
        from = end;
    }
    out
}

/// Byte ranges of the English passages of `text`: three words or more, two of them strong.
pub fn find(text: &str, known: &dyn Fn(&str) -> bool) -> Vec<(usize, usize)> {
    let words = words(text, known);
    // what stands before word k (after the last one for k = words.len())
    let gap = |k: usize| &text[if k == 0 { 0 } else { words[k - 1].end }..words.get(k).map_or(text.len(), |w| w.start)];
    // only a space stands there: the clause goes on
    let inside = |k: usize| k > 0 && k < words.len() && gap(k).chars().all(char::is_whitespace);
    let mut out = Vec::new();
    let mut next = 0;
    while next < words.len() {
        let mut a = next;
        let mut b = a;
        while b < words.len() && words[b].english && (b == a || !gap(b).contains(|c: char| c.is_ascii_digit() || c == '\n')) {
            b += 1;
        }
        next = b.max(a + 1);
        let sure = |k: &usize| words[*k].strong || &text[words[*k].start..words[*k].end] == "I";
        let (Some(first), Some(last)) = ((a..b).find(sure), (a..b).rfind(|&k| words[k].strong)) else { continue };
        // from the first to the last strong word, with the rest of their clauses where all of it is English
        let (from, to) = (a, b);
        (a, b) = (first, last + 1);
        while a > from && inside(a) {
            a -= 1;
        }
        while b < to && inside(b) {
            b += 1;
        }
        (a, b) = (if inside(a) { first } else { a }, if inside(b) { last + 1 } else { b });
        // and the clauses beside it that are English by themselves: three words or more with a strong one (or I), or five
        let own = |a: usize, b: usize| b >= a + 3 && !inside(a) && !inside(b) && (b >= a + 5 || (a..b).any(|k| sure(&k)));
        while let Some(c) = (from..a).rfind(|&k| k == from || !inside(k)).filter(|&c| own(c, a)) {
            a = c;
        }
        while let Some(c) = (b + 1..=to).find(|&k| k == to || !inside(k)).filter(|&c| own(b, c)) {
            b = c;
        }
        if b >= a + 3 && words[a..b].iter().filter(|w| w.strong).count() >= 2 {
            out.push((words[a].start, words[b - 1].end));
        }
    }
    out
}

/// A first look that needs no lexicon: are there two strong words?
pub fn likely(text: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic()).filter(|w| is_strong(w)).nth(1).is_some()
        || text.contains(['\'', '’']) && ["n't", "n’t", "'re", "’re", "'ve", "’ve", "'ll", "’ll", "I'm", "I’m"].iter().any(|e| text.contains(e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passages() {
        let known = |w: &str| ["mean", "best", "good", "story", "sorry", "about", "point", "morning"].contains(&w);
        let f = |t: &str| find(t, &known).iter().map(|&(a, b)| t[a..b].to_string()).collect::<Vec<_>>();
        assert_eq!(f("Aku bilang, I don't know what you mean. Terus dia pergi."), ["I don't know what you mean"]);
        assert_eq!(f("den sista, that's not the point about this, sa han"), ["that's not the point about this"]);
        assert_eq!(f("ali I don't know pa onda"), ["I don't know"]);
        // one strong word, a title of one or two words, the language's own short words
        for t in ["The Beatles i Rolling Stones", "han var in the zone igen", "is dit of dat", "Zij zegt: the best", "We gaan naar de man"] {
            assert!(f(t).is_empty(), "{t}: {:?}", f(t));
        }
        // what follows a comma is another clause; an everyday word of the language is not English
        let known = |_: &str| true;
        let f = |t: &str| find(t, &known).iter().map(|&(a, b)| t[a..b].to_string()).collect::<Vec<_>>();
        assert_eq!(f("Lui dice sempre that's what you get, sai."), ["that's what you get"]);
        assert_eq!(f("A me no, that's what you get."), ["that's what you get"]);
        assert_eq!(f("To jest the best of the best."), ["the best of the best"]);
        assert_eq!(f("Do customers recognize that they have it? Para pelanggan"), ["Do customers recognize that they have it"]);
        assert_eq!(f("If you want this, then I will try it, dan"), ["If you want this, then I will try it"]);
        assert!(likely("they said that") && !likely("the end") && !likely("l'amore"));
    }
}
