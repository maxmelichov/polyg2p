# Igbo (`ig`)

Rule file `data/rules/ig.rules`: standard Igbo, Ọnwụ orthography. `ị ọ ụ` are `ɪ ɔ ʊ`, `gb kp gw kw nw ny ṅ gh` are
`ɡ͡b k͡p ɡʷ kʷ ŋʷ ɲ ŋ ɣ`, a nasal before a consonant is syllabic. Ordinary text has no tone marks and nothing is guessed; written marks
are read as `˥ ˧ ˩`. Text typed without the dots below keeps `i o u`.

Numbers: 0 to 100 and the powers of ten from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's
"Numeral Systems of the World's Languages" (Numeralbank copy), "Igbo" (nari, puku, nde, ijeri); otu puku 1000, puku abụọ 2000, narị atọ 300
as in the FLORES-200 sentences.

## Accuracy

Gold: the English Wiktionary's Igbo entries with IPA (100 pages, CC BY-SA, evaluation only), split by `sha256(word) % 5`.
The gold marks tone, the headwords do not, so the broad score counts every tone as an error; `lang` leaves tone out.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 63 words | 9.5% / 90.5% | 44.9% / 6.9% |
| test, 14 words, scored once 2026-12-22 | 0.0% / 85.7% | 44.4% / 6.0% |

The sets are small, hence `status = indicative`. espeak-ng has no Igbo voice.

`eval_rules.py ig` without `--gold` takes the longer list `wikt_ig`, which also has single letters and digraphs as entries: dev 80 rows,
`lang` 90.0%, PER 8.2%.

## Known gaps

* Tone, and vowel assimilation across words.
* `n'ụlọ`: the vowel of `na` is elided in the spelling and the `n` is read with the next word.
* Numbers use the decimal count of the standard language, not checked by a native speaker.
