# Cornish (`cor`)

Rules in `data/rules/cor.rules`: the Standard Written Form with the values of Revived Middle Cornish; the letters of the late variety and traditional graphs are read too. Stress on the
penult; long vowels only in stressed words of one syllable. Numbers by twenties (`onan warn ugens`).

**Score.** Reference: the English Wiktionary list (WikiPron `cor_latn_broad, cor_latn_narrow`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **67.9%** of 884
words, 7.8% phone errors with the folds of `tools/collapse_cor.py`; 47.7% and 14.1% without them.
Two of the folds (z = s; i, ɪ, y, ʏ one sound) hide the file's own rules for s and z and for the letters i, y, u: without these two it is 54.5% and 11.5%.

Sources: Wikipedia "Standard Written Form", "Cornish phonology"; Wiktionary number list; K. George in E. Chan, Numeral systems of the world (check of the numbers).

## Known gaps

* The list mixes the middle and the late variety without labels; the late one has ə in weak syllables, not given here.
* Long vowels in longer words, which some speakers have, are not given.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **69.7%** of 211 words, 6.7% phone errors (without the folds of `tools/collapse_cor.py`: 49.8%).
