# Tetum (`tet`)

Rules in `data/rules/tet.rules`, Tetun Dili in the INL spelling and common variants. Double vowels are long, `'` is ʔ, `x` ʃ, `j` ʒ. Stress on the penult, on
a written accent, and on `-aun`. Numbers are the Tetum ones (`rua nulu resin lima`).

**Score.** Reference: the Tetum list of ABVD (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with sha256 %
5 = 0 were kept apart and scored once (2026-12-22): **90.0%** of 20 words, 2.3% phone errors (without the folds of `tools/collapse_tet.py`:
60.0%). On the other 91 (development part): 82.4%. Words and transcriptions were joined by meaning (`tools/concept_gold.py`), so a few pairs
are different words.

Sources: Wikipedia "Tetum language"; Omniglot, numbers in Tetum.

## Scores

## Known gaps

* Portuguese number words, which are also in daily use, are not produced.
