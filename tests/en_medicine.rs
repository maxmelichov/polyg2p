//! Medicine names: the endings of generic names (`data/en_medicine_stems.tsv`) and the names whose maker prints the
//! pronunciation on the US label (`data/en_medicine_names.tsv`). Uses the English data shipped with the Python package.
use polyg2p::{G2p, Lang};

fn engine() -> G2p {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bindings/python/python/polyg2p/data");
    assert!(dir.join("en.lex").exists(), "no en.lex in {}", dir.display());
    G2p::new(Some(&dir))
}

fn check(lang: Lang, cases: &[(&str, &str)]) {
    let g = engine();
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(w, want)| {
            let got = g.phonemize(w, lang);
            (got.trim() != *want).then(|| format!("{w}: {got}, not {want}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Names that are not in the table, two of them invented: the ending places the stress.
#[test]
fn generic_endings() {
    check(
        Lang::En,
        &[
            ("evolocumab", "ˌɛvoʊlˈoʊkjumæb"),
            ("canagliflozin", "kˌænəɡlɪflˈoʊzɪn"),
            ("rosiglitazone", "ɹˌoʊsɪɡlˈɪɾəzoʊn"),
            ("pravastatin", "pɹˌævəstˈæɾɪn"),
            ("pitavastatin", "pˌɪɾəvəstˈæɾɪn"),
            ("cilastatin", "sˌɪləstˈæɾɪn"),
            ("acrylamide", "ɐkɹˈɪləmaɪd"),
            ("velorastatin", "vˌɛlɔːɹəstˈæɾɪn"),
            ("Tamolumab", "təmˈoʊljumæb"),
        ],
    );
}

/// The respelling of the label: wee-GOH-vee, mown-JAHR-OH, ZYE-druh, met-FOR-min.
#[test]
fn printed_names() {
    check(
        Lang::En,
        &[
            ("Wegovy", "wiɡˈoʊvi"),
            ("WEGOVY", "wiɡˈoʊvi"),
            ("Mounjaro", "maʊnʤˈɑːɹoʊ"),
            ("Mounjaro's", "maʊnʤˈɑːɹoʊz"),
            ("Xiidra", "zˈaɪdɹə"),
            ("metformin", "mɛtfˈɔːɹmɪn"),
            // the vowel and the stress that most makers print
            ("trazodone", "tɹˈæzoʊdoʊn"),
            ("atorvastatin", "ətˌɔːɹvəstˈæɾɪn"),
            ("primidone", "pɹˈɪmɪdoʊn"),
            // with marks: ox kar baz′ e peen, sim″ va stat′ in
            ("oxcarbazepine", "ˌɑːkskɑːɹbˈæzəpin"),
            ("simvastatin", "sˌɪmvəstˈæɾɪn"),
        ],
    );
}

/// The British form is made from the same reading: no r before a consonant.
#[test]
fn british() {
    check(Lang::EnGb, &[("metformin", "mɛtfˈɔːmɪn"), ("Wegovy", "wiɡˈəʊvi"), ("evolocumab", "ˌɛvəʊlˈəʊkjumæb")]);
}

/// Other words that happen to end like a medicine.
#[test]
fn ordinary_words() {
    check(Lang::En, &[("contrib", "kˈɑːntɹɪb"), ("spartan", "spˈɑːɹɾən"), ("april", "ˈeɪpɹəl"), ("reservoir", "ɹˈɛzəvwˌɑːɹ")]);
}
