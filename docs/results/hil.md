# Hiligaynon (`hil`)

Rules in `data/rules/hil.rules`, Iloilo/Bacolod standard. Glottal stop before a first vowel, between vowels and for a hyphen before a
vowel; accents of careful texts are read (`á` stress, `à` final `ʔ`, `â` both). Stress: closed penult, last syllable of loans in
`-yon -l -r`, else the penult; pronouns and numerals from the descriptions. Native numbers (`duha ka pulo kag isa`).

Sources: Wikipedia "Hiligaynon language"; omniglot.com numbers page.

## Scores

`tools/eval_rules.py hil`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_hil.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| hil_latn_broad | dev (378) | polyg2p | 87.0% / 2.3% | 95.2% / 0.9% |
| hil_latn_broad | test (88) | polyg2p | 92.0% / 1.3% | 100.0% / 0.0% |

## Known gaps

* The final glottal stop and the stress of most words: not in the spelling, no table with a usable licence was found.
