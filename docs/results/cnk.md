# Khumi (`cnk`)

Rule file `data/rules/cnk.rules`, Latin orthography, regular. **The orthography does not write the tones, so the output has
none.** The letter values were worked out on the development half of the gold. Status: indicative.

## Accuracy (WikiPron `cnk_latn_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 276 | 0.0% / 27.4% | 97.1% / 0.5% |
| test | 66 | 0.0% / 28.6% | 95.5% / 0.9% |

`broad` folds only notation marks, `lang` also `tools/collapse_cnk.py`. espeak-ng has no voice for the language. The test split was scored once.
`lang` leaves out the tones of the gold; the broad row counts each of them as an error.

## Known gaps

* No tones. Numbers follow one list of Paletwa Khumi, spelled here from its transcription; no word for zero.
* 0, 101 to 199 (2,101 to 2,199 and so on too), 1,001 to 1,999 and the numbers above 10,000 are read in Burmese; this is our choice, no source for the language says so.
* The list has nothing between 100 and 200. The word for hundred stands before its number, so without a link 102 would be 200: 101 to 199, 1,001 to 1,999 and the numbers above 10,000 are read in Burmese.
