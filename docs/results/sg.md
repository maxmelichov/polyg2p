# Sango (`sg`)

Rule file `data/rules/sg.rules`: Sango in the official orthography of 1984, which writes tone: circumflex `˥`, diaeresis `˧`, no mark `˩`. `e o` are written `ɛ ɔ`; a vowel before a syllable-final `n` is nasal.

## Accuracy

Gold: the English Wiktionary's Sango entries, 45 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 29 words | 69.0% / 69.0% | 6.7% / 6.7% |
| test, 16 words, scored once 2026-12-22 | 87.5% / 87.5% | 1.9% / 1.9% |

A small set, hence `status = indicative`. Tones count in every row.

espeak-ng has no voice for the language.

## Known gaps

* The SIL dictionary (webonary.org/sango, in French) says that `e o` are written for both `e ɛ` and `o ɔ`, `l r` change places, `nz` is also `ndʒ`, `z` also `ʒ dʒ`; no value is changed.
* A revision that marks a run of equal tones with doubled letters (`tënë` > `tenne`) was proposed in 2019 and is not read.
* `e o` stand for two vowels each; half of the errors are `e` for `ɛ`, `o` for `ɔ`.
* Text typed without the tone marks is read low throughout.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
