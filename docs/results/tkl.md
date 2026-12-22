# Tokelauan (`tkl`)

Rules in `data/rules/tkl.rules`. `g` is ŋ; `f` is ɸ, a rounded hʷ before o and u, h before a; `h` is hʲ before a, o, u. Stress on a long
last vowel, else on the penult.

Sources: Wikipedia "Tokelauan language"; Omniglot, numbers in Tokelauan. The variants of f and h follow the narrow transcriptions of the gold.

## Scores

The gold is small (46 test words).

`tools/eval_rules.py tkl`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_tkl.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| tkl_latn_narrow | dev (294) | polyg2p | 95.6% / 2.0% | 100.0% / 0.0% |
| tkl_latn_narrow | test (46) | polyg2p | 97.8% / 1.0% | 100.0% / 0.0% |

## Known gaps

* The variants of f and h were taken from the notation of the gold (dev part), so the score is not independent evidence for them.
* Stress is not scored.
