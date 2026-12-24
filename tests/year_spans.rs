//! A span of years (`1939–1945`) is read with the language's word for "to".
use polyg2p::{text_pass_digits, Lang};

fn l(code: &str) -> Lang {
    Lang::parse(code).unwrap()
}

#[test]
fn two_years_joined_by_a_dash() {
    for (code, word) in [
        ("en", "to"), ("de", "bis"), ("da", "til"), ("sv", "till"), ("nl", "tot"), ("fr", "à"), ("es", "a"), ("pt", "a"),
        ("pl", "do"), ("cs", "až"), ("sk", "až"), ("sl", "do"), ("et", "kuni"), ("id", "sampai"), ("vi", "đến"),
        ("hr", "do"), ("sr", "do"), ("bs", "do"), ("bg", "до"), ("mk", "до"),
    ] {
        let want = format!("x 1939 {word} 1945 x");
        for written in ["x 1939–1945 x", "x 1939-1945 x", "x 1939 – 1945 x"] {
            assert_eq!(text_pass_digits(written, l(code)), want, "{code}: {written}");
        }
    }
}

#[test]
fn what_is_not_a_span_of_years_stays() {
    for text in [
        "x 1945–1939 x",      // not ascending
        "x 1234-5678 x",      // the second number is no year
        "x 1939–45 x",        // a shortened second year
        "x 1939-1945-1950 x", // a longer chain of groups
        "x 1939–1945a x",     // letters joined to it
        "x 939–1945 x",       // three digits
    ] {
        assert_eq!(text_pass_digits(text, l("da")), text, "{text}");
    }
    // languages that inflect the years or rephrase the span are left alone
    for code in ["it", "tr", "ru", "fi", "hu", "ro", "uk"] {
        assert_eq!(text_pass_digits("x 1939–1945 x", l(code)), "x 1939–1945 x", "{code}");
    }
    // a unit after the span still belongs to both numbers
    assert_eq!(text_pass_digits("x 1939–1945 m x", l("de")), "x 1939 bis 1945 Meter x");
    // an ISO date is still a date
    assert_eq!(text_pass_digits("x 1990-01-05 x", l("de")), "x 5.1.1990 x");
}
