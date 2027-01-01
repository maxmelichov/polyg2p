//! The two Ukrainian tables counted from Wiktionary (share-alike) are counts of word starts and endings, not a word list: no key is a whole word of the
//! source, and the files do not grow. tools/count_tables.py --check counts them again; here are the limits that need no source.

fn rows(file: &str) -> Vec<Vec<&str>> {
    file.lines().map(|l| l.split('\t').collect()).collect()
}

#[test]
fn counts_over_wiktionary_stay_within_their_limits() {
    // longest key, words behind a key, rows
    for (file, longest, words, most) in [(include_str!("../data/uk_stem.tsv"), 8, 2, 18_123), (include_str!("../data/uk_suffix.tsv"), 9, 3, 12_670)] {
        let rows = rows(file);
        assert!(rows.len() <= most, "{} rows", rows.len());
        for r in &rows {
            assert!(r[0].chars().count() <= longest, "{}", r[0]);
            assert!(r[2].parse::<u32>().unwrap() >= words, "{}", r[0]);
        }
        // whole words that were keys in version 0.3.0
        for w in ["мова", "вода", "один", "справи", "тепле", "обіцяє"] {
            assert!(rows.iter().all(|r| r[0] != w), "{w}");
        }
    }
}
