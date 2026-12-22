# Sidaama (`sid`)

Rule file `data/rules/sid.rules`: Sidaama in the Latin orthography of 1993. `c ch x q ph dh` are `tʃʼ tʃ tʼ kʼ pʼ ɗ`, `ʼ` is `ʔ`, doubled letters are long.

## Accuracy

Gold: WikiPron `sid_latn_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 234 words | 90.2% / 96.6% | 3.4% / 1.0% |
| test, 63 words, scored once 2026-12-22 | 85.7% / 93.7% | 4.3% / 1.0% |

The broad errors are double consonants written as two letters.

espeak-ng has no voice for the language.

## Known gaps

* Pitch accent is not written.
* Numbers are not read: no source for the compound numerals was found.
