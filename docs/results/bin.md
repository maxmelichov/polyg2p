# Edo (`bin`)

Rule file `data/rules/bin.rules`: Edo (Bini, Nigeria). `ẹ ọ` are `ɛ ɔ`, `gb kp` `ɡ͡b k͡p`, `gh kh` `ɣ x`, `vb` `ʋ`, `mw` `ʋ̃`; a vowel before a syllable-final `n` and after `m n` is nasal.

## Accuracy

Gold: the English Wiktionary's Edo entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 54 words | 0.0% / 94.4% | 61.2% / 1.3% |
| test, 8 words, scored once 2026-12-22 | 0.0% / 75.0% | 61.7% / 8.9% |

A small set, hence `status = indicative`. The broad errors are the tone marks of the gold.

espeak-ng has no voice for the language.

## Known gaps

* Tone is not in the spelling and is not written.
* Numbers go by twenties, from "Numeral Systems of the World's Languages" (Chan, Numeralbank copy) and the article titles of the Edo Declaration of Human Rights. 101 to 199 and most numbers above 200 have
  no source and are read in English. No Edo word for zero was found; the English word is used (`ziro`), so that 101, 110 and 1001 differ.

101 to 199, 201 to 999, 1,001 to 1,999 and the numbers above 2,000 are read in English; this is our choice, no source for the language says so.
