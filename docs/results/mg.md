# Malagasy (`mg`)

Rule file `data/rules/mg.rules`: standard Malagasy (Merina). `o` is `u`, `y` is `i`, `j` `dz`, `tr dr` `ʈʂ ɖʐ`. Stress falls on the penult, on the
antepenult before the weak endings `-ka -tra -na`, on a final `e`, or where an accent is written. The weak final vowels are written in full.

Numbers: 0 to 100, 1000 and the powers of ten to 10¹¹ (alina, hetsy, tapitrisa, lavitrisa) from UniNum, Google's table of number names
(Ritchie et al. 2019, Numeralbank copy); also in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Malagasy (Merina)".

## Accuracy

Gold: the English Wiktionary's Malagasy entries (kaikki.org extract, CC BY-SA, evaluation only), 296 rows, split by
`sha256(word) % 5`. Many rows are narrow; `lang` folds whispered finals, `ai au` against `aj aw`, `h ʔ` and the kind of r.

| set | word accuracy (broad / lang) | PER (broad / lang) | stress |
|---|---|---|---|
| dev, 181 words | 18.2% / 84.0% | 27.3% / 3.8% | 76.6% of 77 |
| test, 36 words, scored once 2026-12-22 | 22.2% / 88.9% | 30.8% / 4.0% | 62.5% of 8 |

espeak-ng has no Malagasy voice.

`eval_rules.py mg` without `--gold` takes the longer list `wikt_mg`, which also has single letters and digraphs as entries: dev 183 rows,
`lang` 84.2%, PER 3.8%.

## Known gaps

* `-na` is a weak ending in most words but not in all (`hanina`); the written accent decides only when it is there.
* `ao ai` are read `au ai`; speech often contracts them to `o e` (`saosisy`, `karaoty`).
* Numbers put the units first, `amby` below a hundred and `sy` above it; not checked by a native speaker.
