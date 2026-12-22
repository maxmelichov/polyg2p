# Lingala (`ln`)

Rule file `data/rules/ln.rules`: Lingala, with or without `ɛ ɔ` and tone marks. Written tones are read (`˥ ˥˩ ˩˥`), others are not guessed; `e o` typed for `ɛ ɔ` stay `e o`, as in Kinshasa.

## Accuracy

Gold: the English Wiktionary's Lingala entries (kaikki.org extract, CC BY-SA, evaluation only), 31 rows, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 25 words | 8.0% / 96.0% | 24.5% / 0.7% |
| test, 3 words, scored once 2026-12-22 | 0.0% / 100.0% | 23.1% / 0.0% |

Far too few words to call this measured: `status = indicative`. The spelling is close to one letter per sound.

espeak-ng has no voice for the language.

## Known gaps

* Tone.
* French words and names inside a sentence are read with Lingala letters.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
