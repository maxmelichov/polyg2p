# Wolof (`wo`)

Rule file `data/rules/wo.rules`: Wolof of Senegal, official Latin orthography. `e o` are `ɛ ɔ`, `é ó` `e o`, `ë` `ə`, doubled letters and `à` are long, `c j` `tʃ dʒ`. Stress is on the first syllable.

## Accuracy

Gold: the English Wiktionary's Wolof entries (kaikki.org extract, CC BY-SA, evaluation only), 79 rows, split by `sha256(word) % 5`. The 37 example words of the XPF corpus agree in 35
(the other two write `n` for `ɲ ŋ` before a consonant).

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 54 words | 61.1% / 98.1% | 19.0% / 0.5% |
| test, 16 words, scored once 2026-12-22 | 56.2% / 100.0% | 13.9% / 0.0% |

The sets are small. The ALFFA lexicon (32,000 words) spells its phones with the letters of the word and was not used.

espeak-ng has no voice for the language.

`eval_rules.py wo` without `--gold` takes the longer list `wikt_wo`, which also has single letters and digraphs as entries: dev 62 rows,
`lang` 85.5%, PER 5.0%.

## Known gaps

* French words are read with Wolof letters unless they are respelled.
* Final `b j g` are written voiced; speech devoices them.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
