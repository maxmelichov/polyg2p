# Farefare (`gur`)

Rules in `data/rules/gur.rules`: Ghanaian and Burkinabè spelling; `ɩ ʋ` ɪ ʊ, tilde = nasal, doubled vowels long, `'` ʔ, `r` ɾ, `y` ɲ before a nasal vowel. Decimal numbers.

**Score.** Gold: Farefare entries of the English Wiktionary (evaluation only). Development part, 94 words: **89.4%** word accuracy, 4.7% phone errors with the folds of `tools/collapse_gur.py` (34.0% without: the gold marks tone).

Sources: Wikipedia "Farefare language"; "Numeral Systems of the World's Languages" (Chan, Numeralbank copy), "Farefare".

## Known gaps

* Tone is not written.
* The Ghanaian spelling writes i, u also for ɪ, ʊ: read as i, u. The ɣ sound of `g` after open vowels is written ɡ, as in the gold.
* No word for 0 was found. The million (`miileyɔn`) is a loan, spelled in several ways in texts. No `%` word.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **94.1%** of 17 words, 3.2% phone errors (without the folds of `tools/collapse_gur.py`: 35.3%).

0 is read in English; this is our choice, no source for the language says so.
