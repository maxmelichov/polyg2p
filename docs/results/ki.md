# Kikuyu (`ki`)

Rule file `data/rules/ki.rules`: Gĩkũyũ, standard orthography. `ĩ ũ` are `e o`, `e o` are `ɛ ɔ`, `c` `ɕ`, `g` `ɣ`, `b` `β`, `th` `ð`; after a nasal `b d g j` are stops. Tone and most vowel length are
not in the spelling and are not written.

## Accuracy

Gold: the English Wiktionary's Kikuyu entries (kaikki.org extract, CC BY-SA, evaluation only), 1,386 rows, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 956 words | 16.0% / 93.9% | 44.7% / 1.2% |
| test, 242 words, scored once 2026-12-22 | 17.8% / 96.7% | 42.8% / 0.5% |

The broad errors are the tone, downstep and length marks of the gold; `lang` drops them.

espeak-ng has no voice for the language.

## Known gaps

* Text typed without the tildes (`Gikuyu`) is read with `i u`.
* `c` is `ʃ` or `tʃ` for some speakers.
* The word for zero (`kĩbũgũ`) is uncertain.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
