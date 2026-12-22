# Tooro (`ttj`)

Rule file `data/rules/ttj.rules`: Tooro, orthography shared with Nyoro. `b` is `β`, `c j` `tʃ dʒ`, `r` `ɾ`. The high tone of a word said alone falls on the penult and is written `ˈ`; it lengthens the vowel before
a nasal + consonant and in two-syllable words that begin with a vowel.

## Accuracy

Gold: the English Wiktionary's Tooro entries, 677 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 456 words | 8.8% / 94.5% | 16.3% / 1.0% |
| test, 104 words, scored once 2026-12-22 | 8.7% / 96.2% | 15.6% / 0.6% |

The broad errors are the tone marks of the gold. The accent mark agrees with its high tone in 405 of 409 dev words (99.0%).

espeak-ng has no voice for the language.

## Known gaps

* The accent moves in phrases; every word is written as said alone.
* A few numerals and pronouns have a long first vowel that the rules miss (`isatu`, `ibiri`).
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
