# Paiwan (`pwn`)

Rules in `data/rules/pwn.rules`, Central dialect, the official spelling of 2005. `tj dj lj` are c ɟ ʎ, `dr` ɖ, `l` ɭ, `e` ə. Stress on the penult, on the last
syllable when the penult is ə.

Sources: Wikipedia "Paiwan language"; Omniglot, numbers in Paiwan.

## Scores

Indicative only: 19 Wiktionary entries.

`tools/eval_rules.py pwn`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pwn.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_pwn | dev (12) | polyg2p | 75.0% / 4.4% | 100.0% / 0.0% | 0.0% of 1 |
| wikt_pwn | test (4) | polyg2p | 75.0% / 6.2% | 100.0% / 0.0% | - |

## Known gaps

* The stress rule is from general knowledge of the language, not from the pages above; a speaker should check it.
