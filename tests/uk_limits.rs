//! The two Ukrainian tables counted; here are the limits that need no source.

fn rows(file: &str) -> Vec<Vec<&str>> {
    file.lines().map(|l| l.split('\t').collect()).collect()
}

#[test]
fn counts_over_wiktionary_stay_within_their_limits() {
    // longest key, dictionary entries behind a key, rows
    for (file, longest, entries, most) in [(include_str!("../data/uk_stem.tsv"), 8, 3, 1_600), (include_str!("../data/uk_suffix.tsv"), 9, 3, 8_000)] {
        let rows = rows(file);
        assert!(rows.len() <= most, "{} rows", rows.len());
        for r in &rows {
            assert!(r[0].chars().count() <= longest, "{}", r[0]);
            assert!(r[2].parse::<u32>().unwrap() >= entries, "{}", r[0]);
        }
        // whole words that were keys in version 0.3.0
        for w in ["мова", "вода", "один", "справи", "тепле", "обіцяє"] {
            assert!(rows.iter().all(|r| r[0] != w), "{w}");
        }
    }
}
