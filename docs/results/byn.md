# Blin (`byn`)

Rule file `data/rules/byn.rules`: Blin (Eritrea) in the Latin orthography of 1997. `e é` are `ə ɨ`, `c x` `ʕ ħ`, `ch th q` `t͡ʃʼ tʼ kʼ`, `ñ` `ŋ`; a word that begins with a vowel begins with `ʔ`.

## Accuracy

Gold: the English Wiktionary's Blin entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 84 words | 96.4% / 96.4% | 0.8% / 0.8% |
| test, 12 words, scored once 2026-12-22 | 83.3% / 83.3% | 3.6% / 3.6% |

espeak-ng has no voice for the language.

## Known gaps

* Long consonants are often written single (`sesa` [səsːa]).
* Text in Ethiopic script is not covered.
* The rest after hundreds and thousands is set beside them by pattern; no word for 0 or a million. Numbers: D. Appleyard in Chan's "Numeral Systems of the
  World's Languages" (Numeralbank copy).

0 is read in Tigrinya; this is our choice, no source for the language says so.
