# Kayah (`kyu`)

Rule file `data/rules/kyu.rules`: Western Kayah in the Kayah Li script, an alphabet with vowels and tones. Status: indicative.

## Accuracy (WikiPron `kyu_kali_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 101 | 90.1% / 5.7% | 91.1% / 4.1% |
| test | 27 | 66.7% / 11.8% | 66.7% / 11.8% |

`broad` folds only notation marks, `lang` also `tools/collapse_kyu.py`. espeak-ng has no voice for the language. The test split was scored once, before the
change of `ꤡ` below.
The test split is worse than dev (27 words); its errors were not looked at.

Changed since the test split was scored (dev 91.1% -> 91.1%, broad PER 5.1% -> 5.7%): `ꤡ` is the voiceless t͡ɕ of two published descriptions, not the d͡ʒ of
the gold; numbers added, 0 included. `tools/collapse_kyu.py` counts the d͡ʒ of the gold as t͡ɕ, for the language has one affricate only: `lang` PER on dev is 4.1% with that
fold and 4.6% without it; the words right are 91.1% both ways.

Sources: English and Burmese Wikipedia "Kayah Li alphabet"; J. R. Bryant, "Notes on Western Kayah Li Phonology" (Payap University, 1996); Chan, "Numeral
Systems of the World's Languages" (Numeralbank copy).

## Known gaps

* ꤞ is ʂ here; by dialect it is also ɕ, θ or s.
* The Latin spelling of the Kayah Bible and the spelling in Myanmar letters are not read.
* Numbers above a thousand are built from the parts; the sources give 1000 and 2000 only.
* The numbers without words here are read in Burmese; this is our choice, no source for the language says so.
