//! The two Ukrainian tables counted from Wiktionary (share-alike) are the files of version 0.3.0, byte for byte: nothing is added to them. They are
//! older than the limits of tools/uk_stress_limited.py, which is to replace them; then this test holds the new files to those limits.
//! tools/count_tables.py --check compares their sha256.

fn same(file: &str, bytes: usize, fnv1a: u64) {
    let hash = file.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    assert_eq!((file.len(), hash), (bytes, fnv1a));
}

#[test]
fn counts_over_wiktionary_are_the_published_ones() {
    same(include_str!("../data/uk_stem.tsv"), 450493, 0xffe9bd638d7bb552);
    same(include_str!("../data/uk_suffix.tsv"), 303969, 0x3bd5a01f87c1a057);
}
