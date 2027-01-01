//! English inside a text of another language in the Latin script (`Dan aku bilang, I don't know what you mean.`, `to lose weight`):
//! it is found by the everyday English words that the language does not have itself (`data/english_words.txt`) and read by the English
//! engine. A single English word stays with the language, but for Malay and Indonesian, whose speakers say it in English.

use crate::Lang;

include!("english_marks.rs");
// PLACES: the row of each place, counted from 1, 0 for none; ROWS: where the word begins and ends in TEXT, own, never, maybe, sure, short
include!(concat!(env!("OUT_DIR"), "/english_words.rs"));

/// The everyday English words and the languages that have them too.
fn listed(w: &str) -> Option<Marks> {
    let mut at = place(w);
    loop {
        let (from, to, own, never, maybe, sure, short) = ROWS[usize::from(PLACES[at]).checked_sub(1)?];
        if TEXT[from as usize..to as usize] == *w {
            return Some(Marks { own, never, maybe, sure, short });
        }
        at = (at + 1) % PLACES.len();
    }
}

fn marked(lang: Lang) -> Option<usize> {
    let code = if matches!(lang.base(), Lang::Bs | Lang::Sr) { "hr" } else { lang.base().code() };
    MARKED.iter().position(|c| *c == code)
}

/// Languages that say a single English word in English too.
fn singles(lang: Lang) -> bool {
    matches!(lang, Lang::Ms | Lang::Id)
}

/// What has a number: no phone, no plate.
const NUMBERED: &str = " phone account plate tracking order serial invoice card page ticket flight passport parcel room booking reference bill ";

/// What follows the pronoun I in a title (I Love You). Before another capital at the start of a clause it is the word of the language:
/// Swedish I Big Brother, "in".
const AFTER_I: &str = " love am will have want can don't was need know do did think like hate feel got could would should wish see hope never just still miss believe can't won't wanna gotta say ";

/// What follows the verb do. Before anything else at the start of a clause it is the word of the language: Polish do happy hour, "until".
const AFTER_DO: &str = " you we they i it not this that the these those your my people a as something anything nothing what whatever ";

/// Names and phrases of words that some languages have too.
const PHRASES: &str = " wall street | golden gate | black friday | central park | big brother | made in | of course | high noon | black box | open source ";

/// The days are English by themselves: Super Tuesday.
const DAYS: &str = " monday tuesday wednesday thursday friday saturday sunday fridays sundays ";

/// Words that never end a phrase.
const LEADS: &str = " the of and with from your this these our their ";

#[derive(PartialEq, PartialOrd, Clone, Copy)]
enum Kind {
    /// not English, or a word of the language itself
    Own,
    /// English between English words
    Inner,
    /// a short word, which also goes with the English beside it
    Short,
    /// English and not a word of the language as far as the list knows
    Strong,
    /// English for sure: no word of the language is written like it
    Clear,
}

struct Word {
    start: usize,
    end: usize,
    kind: Kind,
    /// the language has it too
    shared: bool,
}

/// The kind of a word in small letters in the language with the marks `at`, and whether the language has it too.
fn kind(w: &str, at: Option<usize>, known: &dyn Fn(&str) -> bool) -> (Kind, bool) {
    if w.contains('\'') && ["n't", "'re", "'ve", "'ll", "'m"].iter().any(|e| w.len() > e.len() && w.ends_with(e)) {
        return (Kind::Clear, false);
    }
    let Some(marks) = listed(w).or_else(|| listed(w.strip_suffix("'s")?)) else {
        // a rarer word: only between English words, and long enough not to be one of the language by chance
        return (if w.is_ascii() && w.len() >= 6 && known(w) { Kind::Inner } else { Kind::Own }, false);
    };
    let Some(at) = at else {
        return (if marks.sure { Kind::Clear } else if marks.short { Kind::Short } else { Kind::Inner }, false);
    };
    let has = |m: u32| m & 1 << at != 0;
    let k = match has(marks.own) {
        true if has(marks.never) => Kind::Own,
        true if marks.short => Kind::Short,
        true => Kind::Inner,
        false if w == "a" => Kind::Short,
        false if has(marks.maybe) && !marks.sure => Kind::Strong,
        false => Kind::Clear,
    };
    (k, has(marks.own))
}

/// Is `w` one of the words of [`PHRASES`]?
fn in_phrase(w: &str) -> bool {
    matches!(
        w,
        "wall" | "street" | "golden" | "gate" | "black" | "friday" | "central" | "park" | "big" | "brother" | "made" | "in" | "of" | "course" | "high" | "noon" | "box" | "open" | "source"
    )
}

fn words(text: &str, lang: Lang, known: &dyn Fn(&str) -> bool) -> Vec<Word> {
    let at = marked(lang);
    let mut out: Vec<Word> = Vec::with_capacity(text.len() / 4);
    let mut from = 0;
    // the word in small letters
    let mut low = String::with_capacity(32);
    // (words of `PHRASES` are few)
    let mut phrases = false;
    while let Some(start) = text[from..].find(crate::chars::letter).map(|i| from + i) {
        // e-commerce is one word
        let letter = singles(lang) && text[start..].as_bytes().get(1) == Some(&b'-') && text[start + 2..].starts_with(crate::chars::letter);
        let rest = &text[start + if letter { 2 } else { 0 }..];
        let w = rest[..rest.find(|c: char| !crate::chars::letter(c) && !matches!(c, '\'' | '’')).unwrap_or(rest.len())].trim_end_matches(['\'', '’']);
        from = text.len() - rest.len() + w.len();
        let mut end = from;
        low.clear();
        if w.is_ascii() {
            low.push_str(w);
            low.make_ascii_lowercase();
        } else {
            low += &w.to_lowercase().replace('’', "'");
        }
        phrases |= in_phrase(&low);
        let (mut k, shared) = kind(&low, at, known);
        // (the i of other languages is `and` or `the`)
        if w == "i" {
            k = Kind::Own;
        }
        // partnernya, sharelah: his partner, do share
        if singles(lang) && k <= Kind::Inner && listed(&low).is_none() && w.is_ascii() {
            let stem = ["nya", "lah"].iter().find_map(|e| low.strip_suffix(e)).filter(|s| s.len() > 2);
            if stem.is_some_and(|s| kind(s, at, known).0 >= Kind::Strong) {
                (k, end) = (Kind::Strong, end - 3);
            }
        }
        // IT, US and AS are abbreviations
        if k >= Kind::Strong && w.len() > 1 && !w.contains(char::is_lowercase) {
            k = Kind::Short;
        }
        out.push(Word { start, end, kind: k, shared });
    }
    // I: before an English word, but not at the start of a clause where it is a word of the language (Italian I Beatles), nor a
    // number after a name (Perang Dunia I); in Malay before any word
    // no: number too (Malay no telefon, no phone)
    if phrases && marked(lang).is_some() {
        for i in 1..out.len() {
            let (a, b) = (&out[i - 1], &out[i]);
            if !in_phrase(&text[a.start..a.end].to_lowercase()) {
                continue;
            }
            let phrase = text[a.start..b.end].to_lowercase();
            let capital = |k: usize| out.get(k).is_some_and(|w| text[w.start..].starts_with(char::is_uppercase));
            // Swedish en central park; German die Made in der Kirsche
            let own = phrase == "central park" && !(capital(i - 1) && capital(i)) || phrase == "made in" && matches!(lang, Lang::De | Lang::Nl | Lang::Af) && !capital(i + 1);
            if !own && PHRASES.contains(&format!(" {phrase} ")) {
                (out[i - 1].kind, out[i].kind) = (Kind::Clear, Kind::Clear);
                (out[i - 1].shared, out[i].shared) = (false, false);
            }
        }
    }
    let own_i = marked(lang).is_some_and(|at| listed("i").is_some_and(|m| m.own & !m.never & 1 << at != 0));
    for i in 0..out.len() {
        let w = &text[out[i].start..out[i].end];
        if w != "I" && !(singles(lang) && w.eq_ignore_ascii_case("no")) {
            continue;
        }
        let space = |k: usize| k > 0 && k < out.len() && text[out[k - 1].end..out[k].start].chars().all(char::is_whitespace);
        let capital = |k: usize| text[out[k].start..].starts_with(char::is_uppercase);
        let strong = space(i + 1) && out[i + 1].kind >= Kind::Strong;
        if singles(lang) && w.eq_ignore_ascii_case("no") {
            // (no phone no nothing is English)
            let next = |k: usize| out.get(k).map_or(String::new(), |w: &Word| format!(" {} ", text[w.start..w.end].to_lowercase()));
            let number = !next(i + 1).is_empty() && NUMBERED.contains(&next(i + 1)) && next(i + 2) != " no " && (i == 0 || out[i - 1].kind == Kind::Own);
            let english = strong && !number || next(i + 1) == " problem " || text[out[i].end..].starts_with([',', '!', '?']);
            out[i].kind = if english { Kind::Strong } else { Kind::Own };
        } else if w == "I" {
            let name = space(i) && capital(i - 1) && out[i - 1].kind == Kind::Own;
            let before = strong || space(i + 1) && out[i + 1].kind == Kind::Short;
            let english = if own_i { before && (space(i) || singles(lang)) } else { before || lang == Lang::Ms };
            out[i].kind = if english && !name { Kind::Strong } else { Kind::Short };
        }
    }
    out
}

/// Byte ranges of the English in `text`: two words or more that only English has, and the English beside them.
pub fn find(text: &str, lang: Lang, known: &dyn Fn(&str) -> bool) -> Vec<(usize, usize)> {
    let words = words(text, lang, known);
    let strong = |k: usize| words[k].kind >= Kind::Strong;
    if !(0..words.len()).any(strong) {
        return Vec::new();
    }
    // what stands before word k (after the last one for k = words.len())
    let gap = |k: usize| &text[if k == 0 { 0 } else { words[k - 1].end }..words.get(k).map_or(text.len(), |w| w.start)];
    // only a space stands there: the clause goes on
    let inside = |k: usize| k > 0 && k < words.len() && gap(k).chars().all(char::is_whitespace);
    // a number, an address or a line end between two words
    let apart = |g: &str| g != "-" && (!g.contains(char::is_whitespace) || g.contains(|c: char| crate::chars::letter_or_number(c) || matches!(c, '\n' | '@' | '_' | '/')));
    // the word is part of a longer one: `mp3`, a word with an ending of the language after a hyphen (Malay `di-share` is two)
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || matches!(c, '_' | '&') || c == '-' && !singles(lang));
    let mut out = Vec::new();
    let mut next = 0;
    while next < words.len() {
        let from = next;
        let mut to = from;
        // (two words in a row that the language has as well end it)
        while to < words.len() && words[to].kind != Kind::Own && (to == from || !apart(gap(to)) && (to < from + 2 || words[to - 1..=to].iter().any(|w| w.kind != Kind::Inner))) {
            to += 1;
        }
        next = to.max(from + 1);
        let (Some(first), Some(last)) = ((from..to).find(|&k| strong(k)), (from..to).rfind(|&k| strong(k))) else { continue };
        // from the first to the last strong word, with the rest of their clauses where all of it is English
        let many = (from..to).filter(|&k| strong(k)).count() > 2;
        let goes = |k: usize| words[k].kind != Kind::Inner || many;
        let (mut a, mut b) = (first, last + 1);
        while a > from && inside(a) && goes(a - 1) {
            a -= 1;
        }
        while b < to && inside(b) && goes(b) {
            b += 1;
        }
        (a, b) = (if inside(a) { first } else { a }, if inside(b) { last + 1 } else { b });
        // by the way: though the language has a word `by`; but A happy hour, I Rolling Stones, Do Black Friday, where the first word is its own
        let spaced = |k: usize| format!(" {} ", text[words[k].start..words[k].end].to_lowercase());
        let capital = |k: usize| text[words[k].start..].starts_with(char::is_uppercase);
        let is = |k: usize, w: &str| text[words[k].start..words[k].end].eq_ignore_ascii_case(w);
        if a > from && inside(a) && is(a, "the") && is(a - 1, "by") {
            a -= 1;
        } else if a < first && words[a].shared && (is(a, "a") || is(a, "do") && !AFTER_DO.contains(&spaced(a + 1)) || capital(a + 1) && !many && !singles(lang) && !is(a + 1, "i") && !(is(a, "i") && AFTER_I.contains(&spaced(a + 1)))) {
            a += 1;
        }
        // behind the scenes: the word after it belongs to an article or a preposition
        if b < to && inside(b) && LEADS.contains(&spaced(b - 1)) {
            b += 1;
        }
        if a > 0 && part(gap(a).chars().last()) || b < words.len() && part(gap(b).chars().next()) {
            continue;
        }
        // three words with two that are English for sure; or two side by side (week-end is one word), one of them for sure, and not more
        // words that the language has too
        let count = |f: &dyn Fn(&Word) -> bool| words[a..b].iter().filter(|w| f(w)).count();
        let clear = count(&|w| w.kind == Kind::Clear);
        let two = (a + 1..b).any(|k| strong(k) && inside(k) && (strong(k - 1) || k > a + 1 && strong(k - 2) && !words[k - 1].shared && inside(k - 1)));
        let pair = marked(lang).is_some() && two && clear > 0 && count(&|w| w.kind >= Kind::Strong) >= count(&|w| w.shared);
        let day = marked(lang).is_some() && (a..b).any(|k| DAYS.contains(&spaced(k)));
        if singles(lang) || clear > 1 && b >= a + 3 || pair || day {
            out.push((words[a].start, words[b - 1].end));
        }
    }
    out
}

/// `text` with its English as single words of code points of their own, which go through the sentence pass of the language untouched;
/// `None` when it has no English.
pub fn lend(text: &str, lang: Lang, known: &dyn Fn(&str) -> bool) -> Option<String> {
    // (as if every rarer word were English first: most texts never need the lexicon)
    if find(text, lang, &|_| true).is_empty() || !known("the") {
        return None;
    }
    let (mut out, mut from) = (String::with_capacity(text.len() * 2), 0);
    for (a, b) in find(text, lang, known) {
        out += &text[from..a];
        out.extend(text[a..b].chars().map(|c| char::from_u32(LENT + c as u32).filter(|&c| is_lent(c)).unwrap_or(' ')));
        from = b;
    }
    Some(out + &text[from..])
}

const LENT: u32 = 0xF_0000;

pub fn is_lent(c: char) -> bool {
    (LENT..LENT + 0xFFFE).contains(&(c as u32))
}

pub fn unlend(w: &str) -> String {
    w.chars().map(|c| if is_lent(c) { char::from_u32(c as u32 - LENT).unwrap_or(c) } else { c }).collect()
}

/// The sounds of English that a language writes with others, each pair one sound and what stands for it (nothing: it is not said).
/// Speakers say English words with the sounds of their own language: Malay `fon`, `wik`, French `tiŋs`. The words come from the Scottish
/// accent, which keeps the r and the vowels of the spelling as they do. Capitals: E ˈface, O ˈgoat, A ˈprice, B ˈmouth, C ˈchoice, V ˈstrut, R ˈstart.
const SOUNDS: &[(&[&str], &str)] = &[
    (&["ms", "id"], "ɪi ʊu ɔo Ee Oo"),
    (&["vi"], "ɪi ʊu Ee Oo"),
    (&["ca"], "ɪi ʊu Ee Oo Aaj Baw Cɔj h"),
    (&["cs"], "ɪi ʊu ɔo əe ɛe Eeɪ Ooʊ Coɪ wv"),
    (&["da"], "ɪi ʊu wv zs ʃɕ ʒɕ ʧtɕ ʤdj Eɛj Oɔw Aɑj Bɑw Cʌj ɹʁ"),
    (&["de"], "wv iiː uuː Eeː Ooː ɹɾ"),
    (&["es"], "ɪi ʊu ɔo əe ɛe zs vb ʒʝ hx Eeɪ Oo Coɪ ɹɾ"),
    (&["et"], "ɪi ʊu ɔo əe ɛe aɑ Vɑ Aɑi Bɑu zs wv Eei Oou Coi"),
    (&["fi"], "ɪi ʊu ɔo əe ɛe zs ʒs wv Eei Oou Aai Bau Coi"),
    (&["fr"], "ɪi ʊu h Ee Oo Aaj Baw Cɔj ɹʁ"),
    (&["hr", "sr", "bs"], "ɪi ʊu ɔo əɛ wv hx Eɛj Oo Aai Bau Coi"),
    (&["hu"], "ɪi ʊu ɔo əɛ aɛ Rɑr Vɑ Aɑj Bɑu wv ŋnɡ Eeːj Ooː Coj"),
    (&["it"], "ɪi ʊu əe h Eeɪ Oo"),
    (&["lt"], "əɛ wv hɣ Eei Ooː Aai Bau Cɔi"),
    (&["lv"], "ɪi ʊu ɔo əɛ hx Eɛi Oo Aai Bau Coi"),
    (&["nl"], "wʋ Eeː Ooː"),
    (&["pl"], "ɪi ʊu əɛ hx Eɛj Oɔw Aaj Baw Cɔj"),
    (&["pt"], "ɪi ʊu hx Eeɪ Ooʊ ɹɾ"),
    (&["ro"], "ɪi ʊu ɔo ɛe Eeɪ Ooʊ"),
    (&["sk"], "ɪi ʊu ɔo əe ɛe wv Eej Oou Aaj Bau Coj"),
    (&["sl"], "ɪi ʊu wʋ vʋ hx Eɛj Oɔu̯ Aai Bau Cɔi"),
    (&["sv"], "zs ʒʃ wv Eɛj Ooʊ"),
    (&["nb"], "aɑ Vɑ zs ʒʃ wv Eæɪ Ooʊ Aɑɪ Bæʉ"),
    (&["lb"], "wv iiː uuː Eeː Ooː ɹʀ"),
    (&["tr"], "ɪi ʊu əɛ wv ŋnɡ Eɛj Oɔ Aaj Bau Raɾ ɹɾ"),
    (&["af"], "ɪə aɐ Vɐ wv zs ʒʃ Eəi Oʊə Aɑi Bəu Cɔi"),
];

/// The table of a language, for [`native`].
pub fn sounds(lang: Lang) -> Option<&'static str> {
    SOUNDS.iter().find(|s| s.0.contains(&lang.base().code())).map(|s| s.1)
}

/// The English `said` in the sounds of a language; `say` reads it in the Scottish accent.
pub fn native(said: &str, own: &str, say: impl Fn(&str) -> String) -> String {
    let mut s = say(said).trim_end_matches('.').to_string();
    // camera, pizza: the last a is said as it is written
    let a = if own.split(' ').any(|p| p == "aɛ") { "ɑ" } else { "a" };
    let bare = |p: &str| p.trim_end_matches(|c: char| !crate::chars::letter(c)).replace(['ˈ', 'ˌ'], "");
    for w in said.split(|c: char| !crate::chars::letter(c)).filter(|w| w.len() > 1 && w.ends_with('a')) {
        let alone = bare(&say(w));
        let last = |p: &str| match p.rfind(['ə', 'ɐ']) {
            Some(at) if bare(p) == alone && alone.ends_with(['ə', 'ɐ']) => format!("{}{a}{}", &p[..at], &p[at + 'ə'.len_utf8()..]),
            _ => p.to_string(),
        };
        s = s.split(' ').map(last).collect::<Vec<_>>().join(" ");
    }
    for (a, b) in [("ɚ", "əɹ"), ("ɹɹ", "ɹ"), ("aɹ", "R"), ("eː", "E"), ("oː", "O"), ("ː", ""), ("aɪ", "A"), ("aʊ", "B"), ("ɔɪ", "C"), ("ʍ", "w"), ("ɐ", "ə"), ("ᵻ", "ɪ"), ("ʌɹ", "əɹ"), ("ʌ", "V"), ("θ", "t"), ("ð", "d")] {
        s = s.replace(a, b);
    }
    if !own.contains('R') {
        s = s.replace('R', "aɹ");
    }
    for pair in own.split(' ').chain("ɹr Va Ee Oo Aaɪ Baʊ Cɔɪ".split(' ')) {
        let (from, to) = pair.split_at(pair.chars().next().map_or(0, char::len_utf8));
        s = s.replace(from, to);
    }
    // (a language without ŋ: think, thing)
    s.replace("nɡk", "nk").replace("nɡɡ", "nɡ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(t: &str, lang: Lang) -> Vec<&str> {
        find(t, lang, &|w| matches!(w, "jurisdiction" | "recreational" | "jinnah" | "abdullah")).into_iter().map(|(a, b)| &t[a..b]).collect()
    }

    #[test]
    fn the_table_is_the_file() {
        let file = include_str!("../data/english_words.txt");
        let words: std::collections::HashMap<_, _> = read_words(file).collect();
        assert_eq!(words.len(), ROWS.len());
        for w in words.keys() {
            for x in [w.to_string(), format!("{w}s"), format!("x{w}"), w[1..].to_string(), w[..w.len() - 1].to_string()] {
                assert_eq!(listed(&x), words.get(x.as_str()).copied(), "{x}");
            }
        }
    }

    #[test]
    fn phrase_words() {
        assert!(PHRASES.split([' ', '|']).filter(|w| !w.is_empty()).all(in_phrase));
    }

    #[test]
    fn passages() {
        for (lang, t, want) in [
            (Lang::Id, "Aku bilang, I don't know what you mean. Terus dia pergi.", "I don't know what you mean"),
            (Lang::Sv, "den sista, that's not the point about this, sa han", "that's not the point about this"),
            (Lang::Hr, "ali I don't know pa onda", "I don't know"),
            (Lang::It, "Lui dice sempre that's what you get, sai.", "that's what you get"),
            (Lang::Pl, "To jest the best of the best.", "the best of the best"),
            (Lang::Id, "Do customers recognize that they have it? Para pelanggan", "Do customers recognize that they have it"),
            (Lang::De, "Er sagte by the way nichts", "by the way"),
            (Lang::Fr, "elle dit this is what you want, alors", "this is what you want"),
            (Lang::Es, "under the jurisdiction of the court", "under the jurisdiction of the court"),
            (Lang::Hr, "ono behind the scenes, znaš", "behind the scenes"),
            (Lang::Sw, "alisema I know that you want, basi", "I know that you want"),
        ] {
            assert_eq!(found(t, lang), [want], "{t}");
        }
    }

    #[test]
    fn single_words() {
        for (lang, t, want) in [
            (Lang::Ms, "aku pun nak satisfy je", &["satisfy"][..]),
            (Lang::Ms, "I macam nak lose weight, tapi", &["I", "lose weight"]),
            (Lang::Ms, "no phone no nothing kita communicate", &["no phone no nothing", "communicate"]),
            (Lang::Ms, "recreational itu, Jinnah dengan Abdullah", &["recreational"]),
            (Lang::Ms, "no telefon e-commerce, no problem", &["e-commerce, no problem"]),
            (Lang::Id, "nak di-share ke partnernya", &["share", "partner"]),
            (Lang::Id, "tenang, no problem", &["no"]),
            // the words of the language, loans, abbreviations, numerals and addresses
            (Lang::Ms, "main air dengan kawan di hotel AS", &[]),
            (Lang::Id, "Perang Dunia I di studio film", &[]),
            (Lang::Id, "I Made Wirawan ikut kelas daring", &[]),
            (Lang::Ms, "bagi no phone awak, love/phone", &["phone", "love", "phone"]),
            (Lang::Ms, "partnernya", &["partner"]),
            (Lang::Ms, "tanah merekah, warkah itu, mereka rebut", &[]),
            (Lang::Pl, "I Love You to film", &["I Love You"]),
            (Lang::Sv, "I Big Brother är det fest", &["Big Brother"]),
            (Lang::Sv, "I mean, keep it", &["I mean, keep it"]),
            (Lang::Pl, "Do Black Friday dwa dni", &["Black Friday"]),
            (Lang::De, "am Super Tuesday war", &["Tuesday"]),
            (Lang::De, "an der Wall Street war", &["Wall Street"]),
            (Lang::Nl, "de Golden Gate zag", &["Golden Gate"]),
            (Lang::De, "die Made in der Kirsche", &[]),
            (Lang::Pl, "Do happy hour dwie minuty", &["happy hour"]),
            (Lang::Pl, "do you know what", &["do you know what"]),
            (Lang::Nl, "Ik ben, by the way, twee updates verder by the way hoor", &["by the way", "by the way"]),
            (Lang::Hu, "A happy hour este van", &["happy hour"]),
            (Lang::De, "Der Idiot war intelligent, die Demo illegal", &[]),
            (Lang::Nl, "De printer is defect, het team won", &[]),
            (Lang::Nb, "Hun er like pent kledd", &[]),
            (Lang::De, "das weight ist gut", &[]),
            (Lang::Fi, "love-night-kappale", &[]),
            (Lang::Fr, "ce week-end avec Star Trek", &[]),
            (Lang::Pl, "w ten weekend Breaking Bad", &["Breaking Bad"]),
            (Lang::It, "lo so, lo so. I Breaking Bad", &["Breaking Bad"]),
            (Lang::Sw, "phone love", &[]),
        ] {
            assert_eq!(found(t, lang), want, "{t}");
        }
    }

    #[test]
    fn list_in_order() {
        let words: Vec<&str> = include_str!("../data/english_words.txt").lines().filter(|l| !l.starts_with('#')).map(|l| l.split(' ').next().unwrap()).collect();
        assert!(words[1..].windows(2).all(|w| w[0] < w[1]));
        assert!(SURE.split_whitespace().chain(SHORT.split_whitespace()).all(|w| listed(w).is_some()));
    }
}
