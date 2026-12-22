# Hamer (`amf`)

Rule file `data/rules/amf.rules`: Hamer (Ethiopia) in the orthography of the published grammar. An acute is the high tone `˥`, a word of one syllable is high without the mark, doubled letters are long, a word that begins with a vowel begins with `ʔ`.

## Accuracy

Gold: the English Wiktionary's Hamer entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 473 words | 81.4% / 97.0% | 4.7% / 0.8% |
| test, 123 words, scored once 2026-12-22 | 78.9% / 99.2% | 5.3% / 0.1% |

Tones count in every row. The broad errors are narrow detail of part of the gold ([β], [ɾ], aspiration), which `lang` folds.

espeak-ng has no voice for the language.

## Known gaps

* Text without accents is read without tone.
* Numbers are not read: no checked source for the compound numerals was found.
