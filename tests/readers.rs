//! Rule-file languages whose script leaves vowels out, read through their model (`<code>.g2p`, src/reader.rs).
//! Uses the data shipped with the Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("fa.g2p").exists() && dir.join("ur.g2p").exists(), "no models in {}", dir.display());
    G2p::new(Some(&dir))
}

fn say(g: &G2p, code: &str, t: &str) -> String {
    g.phonemize(t, Lang::parse(code).unwrap()).trim().to_string()
}

/// The ezafe, the vowels, the stress of enclitics and of the verb prefix.
#[test]
fn persian() {
    let g = engine();
    for (t, want) in [
@FA@
    ] {
        assert_eq!(say(&g, "fa", t), want, "{t}");
    }
}

/// Words that the sentence decides (میں, کیا), numbers in lakh, a mark of the author.
#[test]
fn urdu() {
    let g = engine();
    for (t, want) in [
@UR@
    ] {
        assert_eq!(say(&g, "ur", t), want, "{t}");
    }
}
