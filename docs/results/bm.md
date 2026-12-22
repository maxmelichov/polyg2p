# Bambara (`bm`)

Rule file `data/rules/bm.rules`: Bambara in the official Malian orthography. A vowel before a syllable-final `n` is nasal, a nasal before a consonant at the start of a word is syllabic. Tone is not in ordinary spelling and is not written.

Numbers: 0 to 100, 1000 and the powers of ten from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy), which
writes wa, milyɔn, milyari; waa as in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Bambara", miliyɔn and miliyari
as in the FLORES-200 sentences. ni joins every part.

## Accuracy

Gold: the English Wiktionary's Bambara entries, 85 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 55 words | 3.6% / 83.6% | 39.4% / 4.9% |
| test, 22 words, scored once 2026-12-22 | 9.1% / 81.8% | 40.0% / 7.1% |

All gold rows are narrow and mark tone, a contour by writing the vowel twice; `lang` drops tone and length. A small set, hence `status = indicative`.

espeak-ng has no voice for the language.

## Known gaps

* Compounds above 100 follow the pattern of the numbers below; not checked by a native speaker.
* Tone, and the length of a final vowel.
* French loans keep the spelling of French in many texts.
