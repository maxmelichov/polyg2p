# Tashelhit (`shi`)

Rule file `data/rules/shi.rules`: Tashelhit in the Latin Berber orthography. `c j x ɣ ḥ ɛ` are `ʃ ʒ χ ɣ ħ ʕ`, letters with a dot below are pharyngealised (`dˤ`), doubled letters long. No schwa and no stress are written.

## Accuracy

Gold: WikiPron `shi_latn_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 400 words | 92.5% / 96.5% | 2.9% / 1.1% |
| test, 100 words, scored once 2026-12-22 | 93.0% / 96.0% | 2.2% / 0.9% |

The broad errors are double consonants written as two letters.

espeak-ng has no voice for the language.

## Known gaps

* `r l` next to an emphatic are often emphatic too (`aḍar` [adˤarˤ]); this is not written.
* Moroccan text in Arabic script is not covered; Tifinagh is read by `tzm`.
* The simple number words come from Wiktionary and Wikipedia; how they are joined in compounds was written without a grammar at
  hand and needs a native speaker's check.
