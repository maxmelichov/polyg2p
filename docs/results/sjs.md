# Senhaja de Srair (`sjs`)

Rules in `data/rules/sjs.rules`: the Berber Latin alphabet, `c j` ʃ ʒ, `č ǧ` t͡ʃ d͡ʒ, `ɣ x` ʁ χ, `e` ə (u before w, i before y), dotted letters emphatic,
double consonants long. No word stress is marked. Numbers are the Arabic words used in Ketama (`waḥed u ɛicrin` 21); from 300 by the Tarifit pattern.

**Score.** Reference: WikiPron, broad (`sjs_latn_broad`). Development part, 674 words: 89.2% broad, 2.7% phone errors; 91.7% / 1.4% with the fold of
`tools/collapse_sjs.py` (a long consonant written twice or with ː).

Sources: Wikipedia "Senhaja de Srair language" (after Gutova 2021); Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Senhaja Berber".

## Known gaps

* Nearly all errors are emphatic r written without its dot (`ceffar` with rˤ). The vowel colours next to back and emphatic consonants are not written.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **97.1%** of 171 words, 0.5% phone errors (without the folds of `tools/collapse_sjs.py`: 92.4%).

0 is read in Arabic; this is our choice, no source for the language says so.
