# Nasa Yuwe (`pbb`)

Rule file `data/rules/pbb.rules`; the sources are named at its top.

**Score.** Reference: the word lists of Johansson et al. 2020 ([lexibank](https://github.com/lexibank/johanssonsoundsymbolic), CC BY 4.0),
dictionary words transcribed by the authors. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 39 words,
0.0% phone errors (without the folds of `tools/collapse_pbb.py`: 28.2%). On the other 146 (development part): 96.6%. The dictionary's
phonetic letters were put into the spelling in use by the table RESPELL of `tools/cldf_gold.py`, so this tests the rules, not the spelling.

## Known gaps

* Numbers are the list of T. Rojas Curieux in Chan's collection, put into this spelling: 1 to 299 and thousands; 300 to 999 and zero are read in Spanish, as the New Testament in this language (https://ebible.org/details.php?id=pbb) has all numbers from 20 on.
* No source opened states the stress rule (last syllable but one).
