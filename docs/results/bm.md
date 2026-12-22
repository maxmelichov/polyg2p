# Bambara (`bm`)

Rule file `data/rules/bm.rules`: Bambara in the official Malian orthography. A vowel before a syllable-final `n` is nasal, a nasal before a consonant at the start of a word is syllabic. Tone is not in ordinary spelling and is not written.

## Accuracy

Gold: the English Wiktionary's Bambara entries, 85 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 55 words | 3.6% / 83.6% | 39.4% / 4.9% |
| test, 22 words, scored once 2026-12-22 | 9.1% / 81.8% | 40.0% / 7.1% |

All gold rows are narrow and mark tone, a contour by writing the vowel twice; `lang` drops tone and length. A small set, hence `status = indicative`.

espeak-ng has no voice for the language.

## Known gaps

* Tone, and the length of a final vowel.
* French loans keep the spelling of French in many texts.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
