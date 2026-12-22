# Kayah (`kyu`)

Rule file `data/rules/kyu.rules`: Western Kayah in the Kayah Li script, an alphabet with vowels and tones. Status: indicative.

## Accuracy (WikiPron `kyu_kali_broad.tsv`)

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 101 | 90.1% / 5.1% | 91.1% / 4.1% |
| test | 27 | 66.7% / 11.8% | 66.7% / 11.8% |

`broad` folds only notation marks, `lang` also `tools/collapse_kyu.py`. espeak-ng has no voice for the language. The test split was scored once.
The test split is worse than dev (27 words); its errors were not looked at.

## Known gaps

* ꤞ is ʂ here; by dialect it is also ɕ, θ or s.
* No numbers.
