# Niuean (`niu`)

Rules in `data/rules/niu.rules`. `g` is ŋ, `t` is s before e and i (not in the later loans `telefoni`, `tikulī`). Stress on a long last vowel,
else on the penult.

Sources: Wikipedia "Niuean language"; Chan, "Niue" (R. Clark), numbers (20 is `uafulu`).

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py niu`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_niu.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_niu | dev (14) | polyg2p | 85.7% / 6.2% | 85.7% / 6.2% |
| wikt_niu | test (1) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Known gaps

* Later loans with t before e and i that are not listed are read with s.
