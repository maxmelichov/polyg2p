# Ewe (`ee`)

Rule file `data/rules/ee.rules`: Ewe, standard orthography. `ƒ ʋ` are `ɸ β`, `gb kp` `ɡ͡b k͡p`, `ny` `ɲ`, a tilde is a nasal vowel. Tone is read where it is written (`˥ ˩ ˩˥ ˥˩`) and not guessed. `ͻ ε đ` and other
look-alikes typed for `ɔ ɛ ɖ` are accepted. Numbers follow the CLDR rules for Ewe.

## Accuracy

Gold: the English Wiktionary's Ewe entries (kaikki.org extract, CC BY-SA, evaluation only), 498 rows, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 188 words | 0.5% / 98.9% | 34.3% / 0.2% |
| test, 41 words, scored once 2026-12-22 | 2.4% / 95.1% | 33.6% / 0.8% |

The gold marks tone on every vowel, the headwords do not; `lang` drops tone and folds `l ɾ`, and `w ɣ` (both `ɰ` in the gold), so a confusion
of `w` and `ɣ` does not count.

espeak-ng has no voice for the language.

`eval_rules.py ee` without `--gold` takes the longer list `wikt_ee`, which also has single letters and digraphs as entries: dev 204 rows,
`lang` 99.0%, PER 0.2%.

## Known gaps

* Tone. An Ewe voice trained on this output has to learn tone from the audio.
* The southern `tsi dzi si zi` [tʃi dʒi ʃi ʒi] is not written.
* Number words follow the Unicode CLDR rules, not checked by a native speaker.
