# Lingala (`ln`)

Rule file `data/rules/ln.rules`: Lingala, with or without `ɛ ɔ` and tone marks. Written tones are read (`˥ ˥˩ ˩˥`), others are not guessed; `e o` typed for `ɛ ɔ` stay `e o`, as in Kinshasa.

Numbers: 1 to 2000 from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Lingala" (S. Lukusa), in the words of the
Wiktionary translations of the English number words (nsambo, ntuku, nkama, nkoto); milio, miliare as in the FLORES-200 sentences. na joins
every part.

## Accuracy

Gold: the English Wiktionary's Lingala entries (kaikki.org extract, CC BY-SA, evaluation only), 31 rows, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 25 words | 8.0% / 96.0% | 24.5% / 0.7% |
| test, 3 words, scored once 2026-12-22 | 0.0% / 100.0% | 23.1% / 0.0% |

Far too few words to call this measured: `status = indicative`. The spelling is close to one letter per sound.

espeak-ng has no voice for the language.

`eval_rules.py ln` without `--gold` takes the longer list `wikt_ln`, which also has single letters and digraphs as entries: dev 49 rows,
`lang` 85.7%, PER 4.1%.

## Known gaps

* Compounds above 100 follow the pattern of the numbers below; not checked by a native speaker.
* Tone.
* French words and names inside a sentence are read with Lingala letters.

## 2026-12-23: French spellings and names

French words in Lingala text: `-que(s)` is `k` (`Mozambique`, `classique`), `qu` `k`, `ph` `f`, `th` `t`. The consonant table of Wikipedia "Lingala" has no long
consonants: `ck` and a doubled consonant are one consonant (`Auckland`, `Moll`); `y` between consonants is `i`. An acronym joined by a hyphen is spelled.
