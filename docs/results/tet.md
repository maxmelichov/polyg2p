# Tetum (`tet`)

Rules in `data/rules/tet.rules`, Tetun Dili in the INL spelling and common variants. Double vowels are long, `'` is ʔ, `x` ʃ, `j` ʒ. Stress on the penult, on
a written accent, and on `-aun`. Numbers are the Tetum ones (`rua nulu resin lima`).

**Score.** Reference: the Tetum list of ABVD (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with sha256 %
5 = 0 were kept apart and scored once (2026-12-22): **90.0%** of 20 words, 2.3% phone errors (without the folds of `tools/collapse_tet.py`:
60.0%). On the other 91 (development part): 82.4%. Both are from before the vowel i of the first and last syllable was kept (`lia`, `dia`, `bondia` bondˈia); the list was not at
hand to score it again. Words and transcriptions were joined by meaning (`tools/concept_gold.py`), so a few pairs
are different words.

Sources: Wikipedia "Tetum language"; G. Hull in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy); Wiktionary; Tetum
Wikipedia (`miliaun`). 0 is the Portuguese word, `zeru`, not from a source.

## Scores

## Known gaps

* Portuguese number words, which are also in daily use, are not produced.
* The built numbers end at 10,000: after it two numbers would have the same words (10,001 and 11,000), and no source at hand shows how they are kept apart. Larger ones are read in Portuguese, except whole millions up to ten.
