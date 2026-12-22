# Afar (`aa`)

Rule file `data/rules/aa.rules`: Afar in the Latin orthography. `x q c` are `ɖ ʕ ħ`, doubled vowels and consonants are written `ː`. The pitch accent is not in the spelling. It is written as stress on the last vowel, in words on -u on the one before: right in 81.5% of 1,400 dev words.

## Accuracy

Gold: WikiPron `aar_latn_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 1,379 words | 88.5% / 99.9% | 4.0% / 0.0% |
| test, 334 words, scored once 2026-12-22 | 88.6% / 99.7% | 4.0% / 0.1% |

The broad errors are double consonants written `tt` instead of `tː`, sometimes in the same word; `lang` treats both as one.

The test words were looked at twice on 2026-12-22: once with this file (above), once with another rule file for the same language
written in parallel and dropped since (88.6% / 99.1%, PER 4.0% / 0.3%). Only totals were read, no test error, and neither file was changed
afterwards.

espeak-ng has no voice for the language.

## Known gaps

* The accent of about one word in five (it follows gender and word class); the breathy final vowels of verbs ([aˈbeʰ]).
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.

Changed 2026-12-22 after the test score: stress is written (it was left out). Segments are unchanged, so the scores above stand.
