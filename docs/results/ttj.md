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
* The number words are those of Wiktionary's entries and number list (to 100,000: `kakaaga` 6,000, `omutwaro gumu` 10,000, `emitwaro ebiri` 20,000, hundreds after a thousand without `bikumi`;
  `akakaikuru` a million, which is not used because its plural is not listed: `milioni` is from general knowledge; 11 and 21 are written `na emu` where the list contracts to `n'emu`) and of the list "Tooro" in E. Chan, "Numeral Systems of the World's Languages"; compounds they do not list are by pattern. Numbers from 100,001 to 999,999
  and from two million on are read digit by digit. They need a native speaker's check.
