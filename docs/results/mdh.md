# Maguindanaon (`mdh`)

Rules in `data/rules/mdh.rules`. `e` is `ə`, `j` is `dʒ`, a glottal stop opens a word that begins with a vowel. Stress on the penult, on
the last syllable when the penult is `ə`.

Sources: Wikipedia "Maguindanao language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy); Wiktionary (miliun). No source was found for the zero (siru).

## Scores

`tools/eval_rules.py mdh`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_mdh.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| mdh_latn_broad | dev (169) | polyg2p | 88.2% / 2.1% | 96.4% / 0.7% |
| mdh_latn_broad | test (36) | polyg2p | 88.9% / 2.4% | 94.4% / 1.4% |

## Known gaps

* The stress rule is an assumption: no source has one, and the scores do not count stress. The numeral list of Van Zante stresses several words on the last syllable (`isa dua lima`).
* The glottal stop at the end of a word (`telu`, `pitu`, `sapulu` in the same list) is not in the spelling and is not read.
* Small gold (205 words). Intervocalic `d` (a tap for many speakers) and the lowland `r` for `l` are not modelled.
