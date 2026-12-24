# Paiwan (`pwn`)

Rules in `data/rules/pwn.rules`, Central dialect, the official spelling of 2005. `tj dj lj` are c ɟ ʎ, `dr` ɖ, `l` ɭ, `e` ə. Stress on the penult, on the last
syllable when the penult is ə.

Sources: the official spelling system of 2005 (原住民族語言書寫系統); https://zh.wikipedia.org/wiki/排灣語音系; D. Ho, "Paiwan" (Comparative Austronesian Dictionary, 1995; stress); Wikipedia "Paiwan language"; E. Chan, "Numeral Systems of the World's Languages"; running text of the Paiwan Wikipedia for numbers.

## Scores

Indicative only: 19 Wiktionary entries.

`tools/eval_rules.py pwn`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pwn.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_pwn | dev (12) | polyg2p | 75.0% / 4.4% | 100.0% / 0.0% | 0.0% of 1 |
| wikt_pwn | test (4) | polyg2p | 75.0% / 6.2% | 100.0% / 0.0% | - |

## Known gaps

* Stress on the penult is what the Chinese phonology page and Ho say, and it covers words with suffixes (*kemananga*); that it moves to the last syllable when the penult is ə is in neither and should be checked by a speaker.
  A root of one syllable keeps its stress after a prefix or infix (*pakán*, *kinán*); the spelling does not show the parts, so these come out with stress on the penult.
