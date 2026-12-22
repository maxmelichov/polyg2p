# Pangasinan (`pag`)

Rules in `data/rules/pag.rules`. `e` is `ɨ` in native words and `e` in Spanish loans; the file tells them apart by the letters around
it. `i u` before a vowel are glides. Stress is written on the penult: it is lexical and not in the spelling. The gold is small (229
words, half of them surnames).

Sources: Wikipedia "Pangasinan language"; omniglot.com numbers page.

## Scores

`tools/eval_rules.py pag`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pag.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| pag_latn_broad | dev (186) | polyg2p | 69.9% / 5.7% | 90.9% / 1.9% |
| pag_latn_broad | test (41) | polyg2p | 61.0% / 8.6% | 78.0% / 5.3% |

## Known gaps

* `e` in loans and surnames that the rules do not recognise; the stress of most words.
