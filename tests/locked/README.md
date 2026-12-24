# Locked test files

The locked held-out test files (role `test` in `MANIFEST.tsv`) are no longer in this repository. They live in a
private Hugging Face dataset: fetch them with

    hf download notmax123/polyg2p-tests --repo-type dataset

The dataset README lists every file with its sha256 (which must match `MANIFEST.tsv`), source and licence.
Score each once through its eval tool; do not train or tune on them. Tests that read them
(`tests/am_text.rs`) look in `$G2P_LOCKED_TESTS` (default: the folder `polyg2p-tests` beside this repository) and skip when the
file is absent. The four files that used to sit in `tests/` (am_abbr, am_numerals, ti_guttural_test,
ti_kaikki_test) are still in git history.
