# Pwo Karen, Western (`pwo`)

Rule file `data/rules/pwo.rules`, Myanmar script. Status: indicative (very small gold).

## Accuracy (WikiPron `pwo_mymr_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev (2026-12-23) | 92 | 60.9% / 22.8% | 91.3% / 5.3% |
| test | 23 | 34.8% / 57.6% | 78.3% / 15.1% |

`broad` folds only notation marks, `lang` also `tools/collapse_pwo.py`. espeak-ng has no voice for the language. The test split was scored once.
The gold writes the tones as accents on the first vowel, hence the broad row. The test split is worse than dev; with 23 words a few words
decide, and the rules were adjusted on dev.

Changed since the test split was scored (dev 91.3%, PER 5.8% -> 5.3%), after the Burmese Wikipedia article on Western Pwo, which has the syllable
table: `ဧ` ɣ (was skipped), the older `နၠ` ɲ, `ူ` ou and `ု` əɯ before the checked signs, the nasal `ု` as ə, `့` ɪɴ; and the numbers.

Sources: English and Burmese Wikipedia "Western Pwo"; Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), for the high tone in 30.

## Known gaps

* No word for 0 in the sources: a 0 by itself is read in Burmese (our choice, no source for the language says so).
* `ဲ` is ai or ɛ and `ီ` ɔ or au; the spelling does not tell them apart. In speech 2, 3, 6, 7 and 9 have a high tone; the written low one is read.
