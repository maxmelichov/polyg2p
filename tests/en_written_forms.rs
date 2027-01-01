//! English written forms (src/en_text.rs) through the whole engine: a written form reads like the words a reader says.
//! Uses the English data committed with the Python package.
use polyg2p::{G2p, Lang};

mod cpu_time;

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

/// US, IT, WHO next to other words in capitals are the words, stressed; so is WHO after a person.
#[test]
fn stressed_words_in_capitals_are_words() {
    same(&[
        ("\"AND HEEDING IT!\" he cried.", "\"And heeding it!\" he cried."),
        ("They said GIVE IT TO US and left.", "They said give it to us and left."),
        ("He is the one WHO DID IT.", "He is the one who did it."),
        ("The man WHO came late.", "The man who came late."),
    ]);
    let g = g2p();
    for (a, b) in [("The US ARMY moved.", "The us army moved."), ("The IT DEPARTMENT is closed.", "The it department is closed."), ("We met WHO staff.", "We met who staff."), ("The NEW US policy.", "The new us policy."), ("A NATO US base.", "A NATO us base."), ("Those WHO officials left.", "Those who officials left."), ("NATO US and UK forces.", "NATO us and UK forces.")] {
        assert_ne!(g.phonemize(a, Lang::En), g.phonemize(b, Lang::En), "{a}");
    }
}

#[test]
fn plurals_of_acronyms_keep_the_reading_of_the_acronym() {
    let g = g2p();
    for w in ["MP", "ATM", "API", "CFO", "MRI", "RV", "LED", "GPU", "MEP", "PIN", "GIF", "PAC"] {
        let one = g.phonemize(w, Lang::En);
        let many = g.phonemize(&format!("{w}s"), Lang::En);
        assert!(many.starts_with(one.trim()) && many.trim().chars().count() == one.trim().chars().count() + 1, "{w}: {one} {many}");
    }
    same(&[("HIs hat HAs gone.", "His hat has gone."), ("YEs.", "Yes.")]);
}

/// Three letters with C, D or M are an acronym unless a heading word stands before them.
#[test]
fn short_numerals_with_c_d_m() {
    same(&[("Chapter CII begins.", "Chapter one hundred two begins."), ("In the year MCM he left.", "In the year nineteen hundred he left."), ("Last year DC passed a law.", "Last year D.C. passed a law."), ("Super Bowl LII.", "Super Bowl fifty two.")]);
    let g = g2p();
    assert!(g.phonemize("The CII index rose.", Lang::En).contains("sˌiːˌaɪˈaɪ"));
}

#[test]
fn dropped_g() {
    let g = g2p();
    for (w, want) in [("takin'", "tˈeɪkɪn"), ("sayin’", "sˈeɪɪn"), ("nothin'", "nˈʌθɪn")] {
        assert_eq!(g.phonemize(&format!("He was {w} it."), Lang::En).split(' ').nth(2), Some(want), "{w}");
    }
    // after a clitic, and inside a quotation that ends later
    for t in ["Give 'em hell, we're takin' it.", "'We were takin' it,' he said.", "He called it 'home' and was takin' it.", "In '99 he was takin' it.", "He said 'takin'' and left."] {
        assert!(g.phonemize(t, Lang::En).contains("tˈeɪkɪn"), "{t}");
    }
    // the mark closes a quotation
    for t in ["From 'Berlin' to 'Paris'.", "‘I am going to Berlin’ he said, ‘tomorrow.’", "I like 'Berlin'. It's the boys' favourite.", "He said ''Berlin'' and left."] {
        assert!(g.phonemize(t, Lang::En).contains("bɚlˈɪn"), "{t}");
    }
}

/// The search for quotation marks is bounded: eight times the text takes about eight times as long, not 64 times. Processor time, and the texts are
/// read in turns, so that a busy machine slows both; the least time of each counts.
#[test]
fn dropped_g_is_linear() {
    let g = g2p();
    let text = |n: usize| "He was takin' it and leavin' them. ".repeat(n);
    let (short, long) = (text(2000), text(16000));
    let time = |t: &str| {
        let from = cpu_time::now();
        std::hint::black_box(g.phonemize(t, Lang::En));
        cpu_time::now() - from
    };
    let (mut one, mut eight) = (f64::MAX, f64::MAX);
    for _ in 0..12 {
        (one, eight) = (one.min(time(&short)), eight.min(time(&long)));
        if eight < one * 24.0 {
            return;
        }
    }
    panic!("{one} s, {eight} s");
}

#[test]
fn upset_before_a_noun() {
    let g = g2p();
    assert!(g.phonemize("It was an upset win for them.", Lang::En).contains("ˈʌpsˌɛt"));
    assert!(g.phonemize("They do not upset winners like him.", Lang::En).contains("ʌpsˈɛt"));
}

#[test]
fn a_quotation_that_opens_with_a_short_word() {
    same(&[("'We were late,' he said.", "We were late, he said."), ("'No.'", "No."), ("'I know.'", "I know."), ("'I'm late.'", "I'm late."), ("the 'in' crowd", "the in crowd")]);
    let g = g2p();
    assert!(g.phonemize("'A' is for apple.", Lang::En).starts_with("ˈeɪ "));
    assert!(g.phonemize("She got a 'D' in maths and an 'A' in art.", Lang::En).contains(" dˈiː "));
    assert!(g.phonemize("Give 'em hell.", Lang::En).contains(" əm "));
    for t in ["rock 'n' roll", "Rock 'N' Roll", "ROCK 'N' ROLL"] {
        assert!(g.phonemize(t, Lang::En).contains(" ən "), "{t}");
    }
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

#[test]
fn a_letter_name_takes_the_possessive() {
    let g = g2p();
    assert_eq!(g.phonemize("the U.K.'s", Lang::En).trim(), format!("{}z", g.phonemize("the U.K", Lang::En).trim()));
}

#[test]
fn capitals_before_a_hyphen_and_a_word() {
    let g = g2p();
    for (a, b) in [("a US-led plan", "a U.S. led plan"), ("an IMF-led plan", "an IMF led plan")] {
        assert_eq!(g.phonemize(a, Lang::En), g.phonemize(b, Lang::En), "{a}");
    }
}

/// Capitals and the words around it settle these readings, with or without the heteronym model.
#[test]
fn readings_settled_by_the_neighbours() {
    let g = g2p();
    for (s, want) in [
        ("The August ceremony was long.", "ˈɔːɡəst"),
        ("He flew from Nice to Rome.", "nˈiːs"),
        ("He is a nice man.", "nˈaɪs"),
        ("Born in Reading, Pennsylvania.", "ɹˈɛdɪŋ"),
        ("I like reading books.", "ɹˈiːdɪŋ"),
        ("It fell at the close of trading.", "klˈoʊz"),
        ("They caught a largemouth bass.", "bˈæs"),
        ("She took a bow.", "bˈaʊ"),
        ("The lead singer left the band.", "lˈiːd"),
        ("They took lead pipes away.", "lˈɛd"),
        ("They live-streamed it.", "lˈaɪv"),
        ("They saw two does and a buck.", "dˈoʊz"),
        ("How many does he want?", "dˈʌz"),
    ] {
        let p = g.phonemize(s, Lang::En);
        assert!(p.contains(want), "{s}: {p}");
    }
}
