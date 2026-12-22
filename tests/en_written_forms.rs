//! English written forms (src/en_text.rs) through the whole engine: a written form reads like the words a reader says.
//! Uses the English data committed with the Python package.
use polyg2p::{G2p, Lang};

fn g2p() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists(), "no English data in {}", dir.display());
    G2p::new(Some(&dir))
}

fn same(pairs: &[(&str, &str)]) {
    let g = g2p();
    let bad: Vec<String> = pairs
        .iter()
        .map(|(w, s)| (w, g.phonemize(w, Lang::En), g.phonemize(s, Lang::En)))
        .filter(|(_, a, b)| a.replace([',', ' '], "") != b.replace([',', ' '], ""))
        .map(|(w, a, b)| format!("{w}\n   {a}\n   {b}"))
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn written_forms_read_like_the_spoken_words() {
    same(&[
        ("The party is on Oct 12.", "The party is on October twelfth."),
        ("They met on 14 August 2003.", "They met on the fourteenth of August two thousand three."),
        ("Pay by 2024-12-31.", "Pay by December thirty first twenty twenty four."),
        ("The shop is open Mon-Fri.", "The shop is open Monday to Friday."),
        ("It costs $1.5 million.", "It costs one point five million dollars."),
        ("A $20 bill fell.", "A twenty dollar bill fell."),
        ("They won 3-1.", "They won three to one."),
        ("Add 1 1/2 cups.", "Add one and a half cups."),
        ("Songs of the '90s.", "Songs of the nineties."),
        ("It weighs 12KG.", "It weighs twelve kilograms."),
        ("They live at 123 Main St.", "They live at one twenty three Main Street."),
        ("We bought twenty-one eggs.", "We bought twenty one eggs."),
    ]);
}

#[test]
fn acronyms_that_look_like_words_are_spelled() {
    let g = g2p();
    for (a, b) in [("The US won.", "The us won."), ("Ask the IT team.", "Ask the it team."), ("The WHO warned us.", "The who warned us.")] {
        assert_ne!(g.phonemize(a, Lang::En), g.phonemize(b, Lang::En), "{a}");
    }
    // capitals for emphasis stay words
    assert_eq!(g.phonemize("It is NOT a NEW car.", Lang::En), g.phonemize("It is not a new car.", Lang::En));
    assert_eq!(g.phonemize("LET US GO", Lang::En), g.phonemize("let us go", Lang::En));
    assert!(g.phonemize("COVID-19", Lang::En).starts_with("kˈoʊvɪd"));
}

#[test]
fn capital_a_inside_a_sentence_is_the_letter() {
    let g = g2p();
    assert!(g.phonemize("Take vitamin A.", Lang::En).ends_with("ˈeɪ."));
    assert!(g.phonemize("Plan A failed.", Lang::En).contains("ˈeɪ "));
    assert!(g.phonemize("A man came.", Lang::En).starts_with('ɐ'));
}

#[test]
fn dates_follow_the_order_of_the_accent() {
    let g = g2p();
    let us = g.phonemize("on 3/4/2021", Lang::En);
    assert_eq!(us, g.phonemize("on March fourth twenty twenty one", Lang::En));
    let gb = Lang::parse("en-gb").unwrap();
    assert_eq!(g.phonemize("on 3/4/2021", gb), g.phonemize("on the third of April twenty twenty one", gb));
}

#[test]
fn words_newer_than_the_dictionary() {
    let g = g2p();
    for (w, p) in [("iPhone", "ˈaɪfˌoʊn"), ("Kubernetes", "kˌuːbɚnˈɛɾiz"), ("gingivitis", "ʤˌɪnʤɪvˈaɪɾɪs")] {
        assert_eq!(g.phonemize(w, Lang::En), p, "{w}");
    }
}
