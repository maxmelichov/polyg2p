# Atayal (`tay`)

Rules in `data/rules/tay.rules`, Squliq. `b` is β, `g` ɣ, `h` ħ, `c` t͡s; c s are palatal before i, y. A ə that the spelling leaves out is put into a cluster at the
start of a word (`qsya'` qəɕja). Stress on the last syllable.

Numbers up to 100 000 follow the Squliq list; from 6 to 9 the free form (`mtzyu'`) differs from the one after tens (`tzyu'`).

Sources: the official spelling system of 2005 (原住民族語言書寫系統); https://zh.wikipedia.org/wiki/泰雅語音系; Wikipedia "Atayal language"; E. Chan, "Numeral Systems of the World's Languages".

## Scores

Gold: Wiktionary transcriptions (14 test words: a rough figure).

`tools/eval_rules.py tay`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_tay.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_tay | dev (52) | polyg2p | 75.0% / 7.3% | 88.5% / 4.9% | 86.0% of 43 |
| wikt_tay | test (15) | polyg2p | 73.3% / 8.9% | 80.0% / 6.3% | 91.7% of 12 |

## Known gaps

* No word for zero.
* Clusters inside a word get no ə.
* 0 is read in Mandarin; this is our choice, no source for the language says so.
