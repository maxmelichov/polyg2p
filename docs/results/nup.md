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
* Numbers are not read: no source for the compound numerals was found.
