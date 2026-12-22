# Waray (`war`)

Rules in `data/rules/war.rules`, Tacloban standard. Glottal stop before a first vowel and between vowels; accents of careful texts are
read. Numbers are native to ten and Spanish from eleven on (`baynte singko`), hundreds and thousands with `gatos`, `yukot`.

Sources: Wikipedia "Waray language" (phonology, numbers).

## Scores

`tools/eval_rules.py war`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_war.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| war_latn_broad | dev (311) | polyg2p | 84.2% / 3.0% | 96.5% / 0.9% |
| war_latn_broad | test (69) | polyg2p | 85.5% / 2.7% | 95.7% / 1.0% |

## Known gaps

* The final glottal stop and the stress of most words: not in the spelling, no table with a usable licence was found.
