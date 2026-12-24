# Gilbertese (`gil`)

Rules in `data/rules/gil.rules`, the present spelling. `b` is p, `bw` pʷ, `mw` mʷ, `ng` ŋ, `w` β, `t` s before i; double letters are long.

Sources: Wikipedia "Gilbertese language"; Blevins and Harrison 1999 as quoted in V. Martínez-Paricio, ROA 1304, and Lee and Timee, "Aspects of the Kiribati grammar" (stress);
S. Harrison in "Numeral Systems of the World's Languages" (Chan, Numeralbank copy).

## Scores

Indicative only: 12 Wiktionary entries. There is no collapse file.

`tools/eval_rules.py gil`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_gil.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_gil | dev (8) | polyg2p | 50.0% / 19.4% | 50.0% / 19.4% | 100.0% of 2 |
| wikt_gil | test (4) | polyg2p | 50.0% / 20.0% | 50.0% / 20.0% | 50.0% of 2 |

## Known gaps

* Stress is on the mora before the last, so a closed last syllable has it (`kamˈea`, `pukˈin`; added after the scores above). The weaker feet of long words are
  not marked. 3000 to 9000 are built like the tens.
* Loans and some words keep t before i (`iti`); the file reads s.
