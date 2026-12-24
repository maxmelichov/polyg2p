# Somali (`so`)

Rule file `data/rules/so.rules`: standard Somali in the Latin script. Long vowels and doubled consonants are written `ː`, a
word-initial vowel gets its glottal stop, `c x q dh kh` are `ʕ ħ q ɖ χ`. The spelling shows neither the pitch accent nor the
front/back set of the vowels (`a` [æ] or [ɑ]); neither is guessed.

Numbers: the words and the order unit, iyo, ten from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Somali" (M.
Tosco); the same words, but the ten first (labaatan iyo kow), in UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank
copy), which gives 100 before a noun as boqol oo. milyan and bilyan as in the FLORES-200 sentences; iyo above 100 by the same pattern.

## Accuracy

Gold: the English Wiktionary's Somali entries (kaikki.org extract, CC BY-SA, evaluation only), 315 rows, split by
`sha256(word) % 5`. Two thirds are narrow transcriptions with tones, so the broad score compares detail that is not in the
spelling; `lang` (tools/collapse_so.py) folds the two vowel sets, tone, devoicing, spirantisation and unreleased stops.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 191 words | 5.2% / 97.9% | 53.9% / 0.5% |
| test, 36 words, scored once 2026-12-22 | 2.8% / 94.4% | 52.6% / 1.7% |

espeak-ng has no Somali voice.

`eval_rules.py so` without `--gold` takes the longer list `wikt_so`, which also has single letters and digraphs as entries: dev 215 rows,
`lang` 94.0%, PER 2.0%.

## Known gaps

* Compound numbers put the unit before the ten (21 `kow iyo labaatan`); many speakers say the ten first. Not checked by a native speaker.
* Pitch accent (`ínan` boy, `inán` girl) and vowel harmony are not written.
* A final apostrophe (`lo'`) is dropped with the punctuation.

## 2026-12-23: sources in the language itself

`-aad` ordinals (`1aad` kowaad, `20aad` labaatanaad, `1000aad` kumaad: Harvard ELIAS, Beginning Somali, "Lambarada") and the articles `ka da ta kii dii tii` are read with
the digits as one word. `dh` after a vowel is `ɽ` (`badh`), and `afar magaca madaxa gabadha` have the long consonant that the spelling hides: Cabdalla Cumar
Mansuur, "Midaynta iyo Horumarinta Af-soomaaliga" (Roma Tre), 2.1.1. He lists `iyo` (iyyo) too; it is left as written. Not measured again.
