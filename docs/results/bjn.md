# Banjarese (`bjn`)

Rules in `data/rules/bjn.rules`, Kuala variety, Indonesian-like spelling. A last `k` is ʔ, `e` ɛ. Numbers: `sawalas` 11, `talu walas` 13, `sambilan
walas` 19, `talung puluh` 30.

21 is `salikur`, 25 `salawi`. Stress on the penult; on the last syllable when
that ends in `ai au ui` (`wadai`) and in words of the form VCV(C) (`idup`, `anam`).

Sources: "Struktur Bahasa Banjar Kuala" (1981, https://repositori.kemdikbud.go.id/2402/, 3.3.1: stress); "Kamus Banjar-Indonesia" (https://repositori.kemdikbud.go.id/2888/, introduction and entries: stress, ʔ between vowels, 21, 25); Wikipedia "Banjarese language"; number words from Tatoeba and the Banjar Wikipedia.

## Scores

Indicative only: a handful of Wiktionary entries. There is no collapse file.

`tools/eval_rules.py bjn`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bjn.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_bjn | dev (11) | polyg2p | 63.6% / 7.5% | 63.6% / 7.5% | 25.0% of 4 |
| wikt_bjn | test (4) | polyg2p | 75.0% / 5.3% | 75.0% / 5.3% | 50.0% of 2 |

## Known gaps

* The endings `-an -i -akan` often take the stress; the file does not move it. The stress score above is from before the stress rules.
* The sound table of the dictionary has a last `k` as k; the file reads ʔ.
