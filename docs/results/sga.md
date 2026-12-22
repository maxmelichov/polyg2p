# Old Irish (`sga`)

Rules in `data/rules/sga.rules`: normalised spelling of the 8th and 9th centuries. Slender consonants beside e i, `c p t` voiced and `b d g m` fricative after a vowel, unstressed vowels
ə or u. Stress on the first syllable, or after the dot of the verbs (`as·beir`).

**Score.** Reference: the English Wiktionary list (WikiPron `sga_latn_broad, sga_latn_narrow`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **71.8%** of 3010
words, 7.1% phone errors with the folds of `tools/collapse_sga.py`; 68.3% and 9.7% without them.

Sources: Wikipedia "Old Irish"; Wiktionary "Appendix:Old Irish pronunciation".

## Known gaps

* No number words: compound numbers are not in the sources; digits are not read.
* Verb prefixes without a dot are known only in a few shapes.
* `c p t` after l n r, and h between vowels (`doicc`), are not shown by the spelling.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **73.8%** of 709 words, 6.6% phone errors (without the folds of `tools/collapse_sga.py`: 70.5%).
