# Kabyle (`kab`)

Rule file `data/rules/kab.rules`: Kabyle in the Latin orthography. `e` is `ə`, `ɣ x c j ḥ ɛ` are `ʁ χ ʃ ʒ ħ ʕ`, doubled letters are long. The spirant values of `b d t k g` are not written. Numbers from 3 on are the Arabic loans of everyday speech.

## Accuracy

Gold: the English Wiktionary's Kabyle entries, 308 rows, most of them written by its pronunciation module, itself a set of rules, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 244 words | 91.8% / 91.8% | 1.7% / 1.7% |
| test, 58 words, scored once 2026-12-22 | 87.9% / 87.9% | 2.4% / 2.4% |

espeak-ng has no voice for the language.

## Known gaps

* Nearly all errors are an emphatic `rˤ` that the spelling writes as plain `r` (`tabrat`).
* Spirantisation (`tabrat` [θaβrˤaθ]) differs by dialect and is not written.
* The simple number words come from Wiktionary and Wikipedia; how they are joined in compounds was written without a grammar at
  hand and needs a native speaker's check.
