# Banjarese (`bjn`)

Rules in `data/rules/bjn.rules`, Kuala variety, Indonesian-like spelling. A last `k` is ʔ, `e` ɛ. Numbers: `sawalas` 11, `talu walas` 13, `sambilan
walas` 19, `talung puluh` 30.

Sources: Wikipedia "Banjarese language"; number words from Tatoeba and the Banjar Wikipedia.

## Scores

Indicative only: a handful of Wiktionary entries. There is no collapse file.

`tools/eval_rules.py bjn`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bjn.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_bjn | dev (11) | polyg2p | 63.6% / 7.5% | 63.6% / 7.5% | 25.0% of 4 |
| wikt_bjn | test (4) | polyg2p | 75.0% / 5.3% | 75.0% / 5.3% | 50.0% of 2 |

## Known gaps

* The stress is put on the penult; three of four marked entries have it on a closed last syllable.
