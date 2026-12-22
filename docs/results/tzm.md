# Tamazight (`tzm`)

Rule file `data/rules/tzm.rules`: Standard Moroccan Amazigh and Central Atlas Tamazight in Tifinagh. One letter, one sound; doubled letters are long. The spirants (`ⵜ` [θ], `ⴷ` [ð]) and the schwas of Central Atlas speech are not in the spelling and
are not written.

## Accuracy

Gold: WikiPron `tzm_tfng_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 532 words | 71.6% / 98.3% | 13.2% / 0.5% |
| test, 126 words, scored once 2026-12-22 | 65.1% / 99.2% | 17.2% / 0.4% |

The broad errors are double consonants written as two letters.

espeak-ng has no voice for the language.

## Known gaps

* A schwa is needed to say most consonant clusters; the output leaves that to the voice.
* `ⵡⵡ` is [ɡɡʷ] in many words.
* The simple number words come from Wiktionary and Wikipedia; how they are joined in compounds was written without a grammar at
  hand and needs a native speaker's check.
