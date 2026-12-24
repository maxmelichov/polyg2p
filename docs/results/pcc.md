# Bouyei (`pcc`)

Rules in `data/rules/pcc.rules`: the Latin spelling of 1985. The file cuts the word into syllables (initial, final, tone letter) and writes the tone as Chao letters:
`l z c x s h` are tones 1 to 6 (˨˦ ˩ ˥˧ ˧˩ ˧˥ ˧), `t` tone 7, a stop without a letter tone 8, `q j f y` the tones of Chinese loans.

**Score.** Development part of WikiPron `pcc_latn_broad` (126 words): 100% of words, without folds. The list is small and has mostly one or two syllables per word.

Sources: Wikipedia "Bouyei language"; Wiktionary (digits); Sun Hongkai in Chan's numeral systems (how they are joined).

## Known gaps

* No text to try it on. Two vowels in a row without a tone letter between them, as in names, can be cut wrongly.
* 1000 and above are read digit by digit: the spelling of the word for thousand was not found. `nyih`, `idt`, `bagt` were spelled from transcriptions.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 27 words, 0.0% phone errors.
