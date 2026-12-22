# Maguindanaon (`mdh`)

Rules in `data/rules/mdh.rules`. `e` is `ə`, `j` is `dʒ`, a glottal stop opens a word that begins with a vowel. Stress on the penult, on
the last syllable when the penult is `ə`.

Sources: Wikipedia "Maguindanao language"; omniglot.com numbers page.

## Scores

`tools/eval_rules.py mdh`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_mdh.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| mdh_latn_broad | dev (169) | polyg2p | 88.2% / 2.1% | 96.4% / 0.7% |
| mdh_latn_broad | test (36) | polyg2p | 88.9% / 2.4% | 94.4% / 1.4% |

## Known gaps

* Small gold (205 words). Intervocalic `d` (a tap for many speakers) and the lowland `r` for `l` are not modelled.
