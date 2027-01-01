//! The tables that ship are counted from all words; those without the test words belong to `tools/held_out_build.py` and must not land in `data/`.
#[test]
fn shipped_tables_know_every_word() {
    assert_eq!(include_str!("../data/counted_from.txt"), "all words\n");
}
