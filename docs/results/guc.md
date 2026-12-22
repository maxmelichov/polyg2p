# Wayuu (`guc`)

Rule file `data/rules/guc.rules`; the sources are named at its top.

**Score.** Reference: the word lists of Johansson et al. 2020 ([lexibank](https://github.com/lexibank/johanssonsoundsymbolic), CC BY 4.0),
dictionary words transcribed by the authors. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **98.1%** of 53 words,
0.3% phone errors (without the folds of `tools/collapse_guc.py`: 30.2%). On the other 177 (development part): 98.9%. The dictionary's
phonetic letters were put into the spelling in use by the table RESPELL of `tools/cldf_gold.py`, so this tests the rules, not the spelling.
