# Limbu (`lif`)

Rule file `data/rules/lif.rules`, Limbu script, regular. No stress mark. Status: indicative (small gold).

## Accuracy (WikiPron `lif_limb_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 87 | 98.9% / 0.5% | 98.9% / 0.5% |
| test | 21 | 100.0% / 0.0% | 100.0% / 0.0% |

`broad` folds only notation marks, `lang` also `tools/collapse_lif.py`. espeak-ng has no voice for the language. The test split was scored once.
There is no collapse file, so both scores are the same.

## Known gaps

* No numbers.
