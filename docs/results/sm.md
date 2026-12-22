# Samoan (`sm`)

Rules in `data/rules/sm.rules`, the formal register (t, n, ŋ; the colloquial one has k and ŋ). The spelling with the glottal stop and
macrons is phonemic; `l` is a tap between a, o, u and i. Stress on a long last vowel or a last diphthong, else on the penult.

Sources: Wikipedia "Samoan language"; Omniglot, numbers in Samoan.

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py sm`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_sm.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_sm | dev (14) | polyg2p | 85.7% / 2.9% | 85.7% / 2.9% |
| wikt_sm | test (4) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Known gaps

* Many texts leave out the glottal stop and the macron; then both are lost.
