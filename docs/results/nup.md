# Nupe (`nup`)

Rule file `data/rules/nup.rules`: Nupe from tone-marked text: `˥ ˩`, no mark `˧`. Nasal vowels before a syllable-final `n` and after `m n`; a nasal with a tone mark is a syllable (`ŋ̩`); consonant + `w y` is `ʷ ʲ`.

## Accuracy

Gold: the English Wiktionary's Nupe entries, tone-marked headword against IPA, 395 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 316 words | 85.4% / 95.9% | 2.3% / 0.7% |
| test, 77 words, scored once 2026-12-22 | 88.3% / 93.5% | 1.8% / 1.1% |

Tones count in every row.

espeak-ng has no voice for the language.

## Known gaps

* Text without tone marks gets mid tones.
* Numbers (Chan, "Nupe"; Banfield and Macintyre 1915): 33 to 39 and the units above 40 are built on the tens after the pattern of 31 and 32; the sources only say that
  33 and 34 count back from 35, without the word. From 300 on Hausa words, tones not marked.
