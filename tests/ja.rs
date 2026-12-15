//! Japanese: readings, accent phrases and accent nuclei. Needs the dictionary of the data pack
//! (`<data>/ja-dic/`); the data directory is taken from `POLYG2P_JA_DATA`, else `POLYG2P_DATA`.
//! Skipped when the dictionary is absent.

use polyg2p::{G2p, Lang};

fn engine() -> Option<G2p> {
    let dir = std::env::var_os("POLYG2P_JA_DATA").or_else(|| std::env::var_os("POLYG2P_DATA"))?;
    let g = G2p::new(Some(std::path::Path::new(&dir)));
    if g.japanese().is_none() {
        eprintln!("ja-dic not found in {:?}: Japanese tests skipped", dir);
        return None;
    }
    Some(g)
}

#[test]
fn accent_minimal_pairs() {
    let Some(g) = engine() else { return };
    let cases = [
        // chopsticks (accent on the first mora) vs bridge (on the last; the fall shows on the particle)
        ("箸を持って橋を渡る", "ha↓ɕio mo↓tte haɕi↓o wataɾɯ"),
        // rain (first mora) vs candy (unaccented)
        ("雨が降る", "a↓meɡa ɸɯ↓ɾɯ"),
        ("飴を舐める", "ameo name↓ɾɯ"),
    ];
    for (text, want) in cases {
        assert_eq!(g.phonemize(text, Lang::Ja), want, "{text}");
    }
}

#[test]
fn phrases_numbers_and_counters() {
    let Some(g) = engine() else { return };
    let cases = [
        ("東京の大学で日本語を勉強しています。", "toːkʲoːno daiɡakɯde nihoŋɡoo beŋkʲoː ɕite ima↓sɯ."),
        // tsuitachi after a month, the counter reading of 20 people, question mark kept
        ("３月１日に２０人が来た？", "saŋ↓ɡatsɯ tsɯitatɕi↓ni nidʑɯː↓niŋɡa ki↓ta?"),
        ("１２３４５円です。", "itɕimaɴ↓ niseɴ↓ sam↓bʲakɯ jon↓dʑɯː ɡo↓endesɯ."),
        // the mark of a heavy syllable goes after its second mora; geminates and the moraic nasal assimilate
        ("本を読んだ。", "hoɴ↓o jon↓da."),
        ("シューズを買った。", "ɕɯː↓zɯo katta."),
        ("学校に行った。", "ɡakkoːni itta."),
    ];
    for (text, want) in cases {
        assert_eq!(g.phonemize(text, Lang::Ja), want, "{text}");
    }
}

#[test]
fn prosody_kana_notation() {
    let Some(g) = engine() else { return };
    let ja = g.japanese().unwrap();
    assert_eq!(ja.prosody_kana("箸を持って橋を渡る"), "^ハ]シヲ#モ]ッテ#ハ[シ]ヲ#ワ[タル$");
    assert_eq!(ja.prosody_kana("飴を舐める"), "^ア[メヲ#ナ[メ]ル$");
}

#[test]
fn closed_symbol_inventory() {
    let Some(g) = engine() else { return };
    // every symbol the Japanese engine writes (after NFD folding: ç = c + U+0327)
    let allowed: Vec<char> = " !,.?abcdehijkmnopstvwzŋɕɡɯɲɴɸɾʑʔʲː\u{0327}↓".chars().collect();
    let text = "ヴァイオリンとティーカップ、ファイルを１０，０００円で買ったよ！「ｶﾀｶﾅ」もABCも3.14もOK？";
    let out = g.phonemize(text, Lang::Ja);
    assert!(!out.is_empty());
    for c in out.chars() {
        assert!(allowed.contains(&c), "unexpected symbol {c:?} in {out}");
    }
}
