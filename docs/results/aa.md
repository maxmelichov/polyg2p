# Afar (`aa`)

Rule file `data/rules/aa.rules`: Afar in the Latin orthography. `x q c` are `ɖ ʕ ħ`, doubled vowels and consonants are written `ː`. The pitch accent is not in the spelling and is not written.

## Accuracy

Gold: WikiPron `aar_latn_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 1,379 words | 88.5% / 99.9% | 4.0% / 0.0% |
| test, 334 words, scored once 2026-12-22 | 88.6% / 99.7% | 4.0% / 0.1% |

The broad errors are double consonants written `tt` instead of `tː`, sometimes in the same word; `lang` treats both as one.

espeak-ng has no voice for the language.

## Known gaps

* Pitch accent; the breathy final vowels of verbs ([aˈbeʰ]).
* Number words come from Wiktionary's numeral entries and the grammars, not checked by a native speaker.
