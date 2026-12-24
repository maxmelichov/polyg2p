# Dongxiang (`sce`)

Rules in `data/rules/sce.rules`. Latin spelling: plain and aspirated stops, `gh kh gv` q qʰ ʁ, i after them ɯ, syllable-final n is ŋ after a o u. Stress on the last syllable.
Numbers: native to ten, Chinese above.

**Score.** Reference: WikiPron `sce_latn_broad`, development part (141 words, no stress in the list): 78.0% of words, 4.3% phone errors;
with n and ŋ folded (`tools/collapse_sce.py`) 96.5% and 0.6%.

Sources: Wikipedia "Santa language" (after Field 1997 and Kim 2003); numbers from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy).

## Known gaps

* r inside loans (ʐ) and loans with other stress are not known to the rules.
* The page's rule for final n and the list disagree in about 25 words; the fold ignores n against ŋ.
* No sample text was at hand. From 10,000 on numbers are read digit by digit.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 27 words, 0.0% phone errors (without the folds of `tools/collapse_sce.py`: 88.9%).
