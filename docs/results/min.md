# Minangkabau (`min`)

Rules in `data/rules/min.rules`, Padang variety. `k` at the end of a syllable is ʔ; `ia ua ea oa` in the last syllable are iə uə eə oə, `uih` ujh.

Sources: Wikipedia "Minangkabau language"; Omniglot, numbers in Minangkabau.

## Scores

Gold: Wiktionary transcriptions (few: a rough figure).

`tools/eval_rules.py min`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_min.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_min | dev (32) | polyg2p | 68.8% / 9.5% | 93.8% / 4.8% | 55.0% of 20 |
| wikt_min | test (10) | polyg2p | 40.0% / 12.3% | 70.0% / 5.3% | 28.6% of 7 |

## Known gaps

* Stress is on the penult; the entries are split between the penult and the last syllable.
