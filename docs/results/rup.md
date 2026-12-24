# Aromanian (`rup`)

Rule file `data/rules/rup.rules`: the standard Latin alphabet (Bitola 1997). *ã* is `ɨ` under stress and `ə` elsewhere, *lj* `ʎ`, *nj* `ɲ`, *ts* `ʦ`, *dz* `ʣ`,
*dh* `ð`, *ea oa* are diphthongs (written `ea oa`, the stress mark stands on the a), final u after one consonant is `ʷ`.

Sources: Wikipedia "Aromanian alphabet"; Russian Wikipedia "Арумынский язык" (after Narumov 2001: free stress, accents of the numbers 1 to 40); Wiktionary, E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy) and Aromanian Wikipedia (milion, milioani) for the number words.
The word shi "and" between a ten and a unit (31 to 99) is not shown by them; a speaker should check it.

## Score (WikiPron `rup_latn_narrow` + Wiktionary `rup`; espeak-ng has no Aromanian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 157 | 80.9% / 3.6% | 93.0% / 1.3% |
| test (once, 2026-12-22) | 35 | 82.9% / 4.0% | 91.4% / 2.5% |

`tools/collapse_rup.py` folds `ɨ`/`ə` (one letter, one phoneme for most descriptions), r and glides.

## Known gaps

* Stress is not written: penult or last, and the noun's own before the article; antepenults (*meturã, fanara*) are not known.
* The Greek and Romanian-style spellings and the Farsherot reading (uvular r, *ea* as `ɛ`) are not modelled. g before e, i in Greek words is `ɣ` for many.
