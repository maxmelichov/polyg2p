# Krio (`kri`)

Rule file `data/rules/kri.rules`: Krio of Sierra Leone in the standard orthography, which is phonemic. `ay aw ɔy` are `aj aw ɔj`.

## Accuracy

Gold: the English Wiktionary's Krio entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 38 words | 0.0% / 100% | 47.7% / 0.0% |
| test, 5 words, scored once 2026-12-22 | 0.0% / 100% | 46.2% / 0.0% |

A small set, hence `status = indicative`. The broad errors are the tone marks of the gold.

espeak-ng has no voice for the language.

## Known gaps

* Tone is not in the spelling and is not written.
* English words in English spelling are read letter by letter.
* Number words up to 1,000 come from omniglot.com, not checked by a native speaker.
