# Middle Irish (`mga`)

Rules in `data/rules/mga.rules`, on top of the Old Irish file. Short unstressed vowels are ə, the old diphthongs `ae oe` one long əː, `bh dh gh mh` and dotted letters are
fricatives. Stress on the first syllable.

**Score.** Reference: the English Wiktionary list (WikiPron `mga_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **79.1%** of 277
words, 5.6% phone errors with the folds of `tools/collapse_mga.py`; 63.5% and 9.5% without them.

Sources: Wikipedia "Middle Irish"; Wiktionary "Appendix:Old Irish pronunciation" (notation).

## Known gaps

* Numbers are read with the Old Irish words of `sga.rules`; the sources give no list for Middle Irish. No word for 0.
* `c p t` after l n r, and doubled or single letters used without system, stay ambiguous.
* No running text was available for the check of letters.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **72.5%** of 51 words, 6.8% phone errors (without the folds of `tools/collapse_mga.py`: 64.7%).

**2026-12-23.** The development figure was taken after the rules for weak vowels and *-mad* of the same day, the test figure before them.
