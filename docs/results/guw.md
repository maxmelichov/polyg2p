# Gun (`guw`)

Rule file `data/rules/guw.rules`: Gungbe in the Nigerian (`ẹ ọ`) and Beninese (`ɛ ɔ ɖ`) spellings, read from tone-marked text: `˥ ˩`, no mark `˧`. Nasal vowels before a syllable-final `n` and after `m n`. Text without tone marks
gets mid tones.

## Accuracy

Gold: the English Wiktionary's Gun entries, tone-marked headword against IPA, 681 rows, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 512 words | 81.6% / 85.0% | 3.7% / 2.9% |
| test, 124 words, scored once 2026-12-22 | 79.8% / 83.1% | 4.2% / 3.3% |

Tones count in every row.

espeak-ng has no voice for the language.

## Known gaps

* Nigerian spelling writes `d` for `d` and `ɖ`, and `h` for `x ɣ h`; the most frequent value is used, `lang` folds the sounds of `h`.
* Mid-tone rows of the gold leave out the nasality after `m`.
* Numbers are read in French (our choice, no source for the language says so): no source for the compound numerals was found.
