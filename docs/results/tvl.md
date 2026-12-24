# Tuvaluan (`tvl`)

Rules in `data/rules/tvl.rules`. Doubled consonants and vowels are long, `g` is ŋ, `gg` ŋː. Every vowel is a syllable; stress on a long
last vowel, else on the penult.

Sources: Wikipedia "Tuvaluan language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), to 2000 (no word for a million was found: from 1,000,000 on the digits are read).

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py tvl`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_tvl.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_tvl | dev (4) | polyg2p | 75.0% / 8.0% | 75.0% / 8.0% |
| wikt_tvl | test (2) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Known gaps

* Vowel length is often not written; dialects differ in which consonants are long.
