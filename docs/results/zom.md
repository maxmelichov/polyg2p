# Zou (`zom`)

Rules in `data/rules/zom.rules`, the Latin alphabet: aw ɔ, final h ʔ, ph th kh aspirated, hl ɬ, u before a vowel w. Tones and length are not written and not in the output. Numbers: `sawm leh khat` 11, `sawmni` 20, `tul` 1000, `tultul` a million.

**Score.** Reference: the narrow pronunciations of the English Wiktionary (`zom_latn_narrow`). Development part, 109 words: 99.1%, 0.2% phone errors with the folds
of `tools/collapse_zom.py` (tone, length, ʌ for short a, glides); without them no word agrees, as the list marks every tone.

Sources: Wikipedia "Zou language".

## Known gaps

* `hl` is not in the table of letters; its value ɬ comes from the word list.
* A syllable boundary before a vowel (gan-ing) is not written, nor is the ʔ there in the output.
* `leh` after hundreds and thousands is by pattern. The Zolai script is not read.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **100.0%** of 25 words, 0.0% phone errors (without the folds of `tools/collapse_zom.py`: 0.0%).
