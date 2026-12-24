//! Short words of a heading in capitals are words, abbreviations stay abbreviations.
use polyg2p::{G2p, Lang};

#[test]
fn headings_in_capitals() {
    let g = G2p::new(None);
    for code in ["llu", "gwr", "sw", "tl"] {
        let read = |t: &str| g.phonemize(t, Lang::parse(code).unwrap());
        assert_eq!(read("NA MA KANI"), read("na ma kani"), "{code}");
        assert_eq!(read("Na kani. NA MA KANI!"), read("Na kani. na ma kani!"), "{code}");
        // one word alone, a word among small letters, a word without a vowel
        assert_ne!(read("NA"), read("na"), "{code}");
        assert_eq!(read("kani NA kani").split(' ').nth(1), Some(read("NA").as_str()), "{code}");
        assert_eq!(read("NA TV KANI").split(' ').nth(1), Some(read("TV").as_str()), "{code}");
    }
    // English and German read their abbreviations in headings as before
    let read = |t: &str, c: &str| g.phonemize(t, Lang::parse(c).unwrap());
    assert_eq!(read("DIE EU UND DIE NATO", "de").split(' ').nth(1), Some(read("EU", "de").as_str()));
    assert_eq!(read("TV UND DIE UNO", "de").split(' ').next(), Some(read("TV", "de").as_str()));
    // ... and their short words as words, in a line of capitals and alone
    let de = |t: &str| read(t, "de");
    assert_eq!(de("ICH BIN DA UND DAS IST GUT."), de("ich bin da und das ist gut."));
    for w in ["und", "ist", "uns", "ich", "ins"] {
        assert_eq!(de(&format!("Das {} so.", w.to_uppercase())), de(&format!("Das {w} so.")), "{w}");
    }
    for w in ["ARD", "ICC", "ALS", "ISS", "BMW"] {
        assert!(de(w).matches(['ˈ', 'ˌ']).count() > 2, "{w}: {}", de(w));
    }
}
