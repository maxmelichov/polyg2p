# Kikuyu (`ki`)

Rule file `data/rules/ki.rules`: Gĩkũyũ, standard orthography. `ĩ ũ` are `e o`, `e o` are `ɛ ɔ`, `c` `ɕ`, `g` `ɣ`, `b` `β`, `th` `ð`; after a nasal `b d g j` are stops. Tone and most vowel length are
not in the spelling and are not written.

Numbers: 1 to 100, 1000 and 2000 from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Gikuyu" (M. Njoroge; E.
Kiarie); magana merĩ 200, magana matatũ 300, mĩrongo ĩna na manana, mirioni 10⁶ as in the FLORES-200 sentences.

## Accuracy

Gold: the English Wiktionary's Kikuyu entries (kaikki.org extract, CC BY-SA, evaluation only), 1,386 rows, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 956 words | 16.0% / 93.9% | 44.7% / 1.2% |
| test, 242 words, scored once 2026-12-22 | 17.8% / 96.7% | 42.8% / 0.5% |

The broad errors are the tone, downstep and length marks of the gold; `lang` drops them.

espeak-ng has no voice for the language.

## Known gaps

* Units after a ten are read in the counting form (*na igĩrĩ*); in speech they agree with the noun. 10⁹ is read as a thousand million. Not checked by a native speaker.
* Text typed without the tildes (`Gikuyu`) is read with `i u`.
* `c` is `ʃ` or `tʃ` for some speakers.
* The word for zero (`kĩbũgũ`) is uncertain.
