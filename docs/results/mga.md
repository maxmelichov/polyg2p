# Middle Irish (`mga`)

Rules in `data/rules/mga.rules`, on top of the Old Irish file. Short unstressed vowels are ə, the old diphthongs `ae oe` one long əː, `bh dh gh mh` and dotted letters are
fricatives. Stress on the first syllable.

**Score.** Reference: the English Wiktionary list (WikiPron `mga_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **74.0%** of 277
words, 6.6% phone errors with the folds of `tools/collapse_mga.py`; 62.1% and 10.5% without them.

Sources: Wikipedia "Middle Irish"; Wiktionary "Appendix:Old Irish pronunciation" (notation).

## Known gaps

* No number words: the sources give no list; digits are not read.
* `c p t` after l n r, and doubled or single letters used without system, stay ambiguous.
* No running text was available for the check of letters.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **72.5%** of 51 words, 6.8% phone errors (without the folds of `tools/collapse_mga.py`: 64.7%).
