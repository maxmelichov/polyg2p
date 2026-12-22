# Pwo Karen, Western (`pwo`)

Rule file `data/rules/pwo.rules`, Myanmar script. Status: indicative (very small gold).

## Accuracy (WikiPron `pwo_mymr_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 92 | 28.3% / 62.2% | 91.3% / 5.8% |
| test | 23 | 34.8% / 57.6% | 78.3% / 15.1% |

`broad` folds only notation marks, `lang` also `tools/collapse_pwo.py`. espeak-ng has no voice for the language. The test split was scored once.
The gold writes the tones as accents, hence the broad row. The test split is worse than dev; with 23 words a few words
decide, and the rules were adjusted on dev.

## Known gaps

* No numbers.
