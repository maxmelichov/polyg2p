# Barngarla (`bjb`)

Rules in `data/rules/bjb.rules`. Spelling of the language revival. `oo` is u, `dh nh lh` dental, `dy ny ly` palatal, `rd rn rl` retroflex, the mark written once for a group of two. Stress on the first syllable.

**Score.** Development part of the Wiktionary list (110 words): **96.4%** of the words, 1.0% phone errors with the folds of `tools/collapse_bjb.py` (r-sounds, nj for ɲ); 66.4% and 8.7% without.

Sources: Wikipedia "Barngarla language", after Zuckermann 2019 and Clendon 2015.

## Known gaps

* The list writes ɹ for `r` and ɾ for `rr`, the alphabet table ɾ and r; the file follows the table.
* The spelling of Schürmann (1844) is not read.
* No numbers: Clendon's grammar (2015, open access, library.oapen.org) has only `gubmanha` one and `galbili` two.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **96.2%** of 26 words, 0.7% phone errors (without the folds of `tools/collapse_bjb.py`: 69.2%).

Digits are read in English; this is our choice, no source for the language says so.
