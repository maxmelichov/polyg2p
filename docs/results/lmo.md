# Lombard (`lmo`)

Status: indicative. Rule file `data/rules/lmo.rules`: Milanese in the classical Milanese spelling (*o* `u`, *ò* `ɔ`, *oeu* `ø`, *u* `y`), long vowel before one
written final consonant, short before two, final devoicing (*noeuv* `nˈøːf`), nasal vowels for vowel + n in the coda (*pan* `pˈãː`).

A stressed vowel before one consonant and a vowel is long (*sira* `sˈiːra`), m before a consonant nasalises (*gamba* `ɡˈãːba`), z is `z`, but `s` at the start and in *-zion*, zz `s`, v beside o silent (*lavorà* `laurˈa`).

Sources: Lombard Wikipedia "Ortografia milanesa"; Italian Wikipedia "Ortografia milanese classica"; German Wikipedia "Lombardische Sprache". Checked against the dev part of wikt_lmo.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Lombard" (A. Tettamanzi, Milanese); milion, miliard by the
pattern of the smaller numbers.

## Score (Wiktionary `lmo`, rows tagged Milanese, Western or Ticinese only; espeak-ng has no Lombard voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 177 | 45.2% / 17.8% | 68.4% / 8.1% |
| test (once, 2026-12-22) | 46 | 43.5% / 17.2% | 67.4% / 9.9% |

The dev row is the present file, on a newer extract of the same entries; the test row is of the older rules and was not run again. On the 330 development words of lmo_latn_broad (all dialects mixed) the change gives 40.3% / 20.1% -> 40.0% / 20.7% broad and
60.6% / 10.5% -> 60.9% / 10.6% lang; the broad loss is vowel length, which the list writes in half of its words.

Lombard has no standard and the gold words are spelled in at least four systems (*chestj, jovedí, cjape* are New Lombard), which this file does not
read. `tools/collapse_lmo.py` folds vowel length, the nasal consonant after a nasal vowel, and notation.

## Known gaps

* Eastern Lombard, Ticinese and the unified spelling. Open or closed e without an accent. z at the start is `s` in one source (taken here) and `z` in the other.

## 2026-12-23

* From "Ortografia milanesa" (Lombard Wikipedia): ô is short (*sô*), z is s at the start and in *-zion*, v is silent between u and i (*ruvina*), 1000 is *milla*. *popol, tavol, articol* have the stress on the penult, *asen, orden, termen* too.
* *cj gj* of the New Lombard spelling are `t͡ʃ d͡ʒ`.
* Development words, two thirds looked at: lang 65.1 -> 67.4%; the third kept apart: 70.8 -> 70.8%, phone errors 8.5 -> 8.1%.
