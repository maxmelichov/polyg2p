# Sakizaya (`szy`)

Rules in `data/rules/szy.rules`, the official spelling of 2005. `'` is ʡ, `^` ʔ, `e` ə, `c` t͡s; c s z are palatal before i. Stress on the last syllable.
Numbers to 99,999,999 (`tusa a bataan idaw ku tulu` 23, `malebut` 1000, `mang` 10,000).

Sources: Wikipedia "Sakizaya language"; number words from the Sakizaya Wikipedia.

## Scores

Gold: Wiktionary transcriptions. There is no collapse file.

`tools/eval_rules.py szy`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_szy.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_szy | dev (588) | polyg2p | 98.3% / 0.4% | 98.3% / 0.4% | 100.0% of 583 |
| wikt_szy | test (124) | polyg2p | 98.4% / 0.3% | 98.4% / 0.3% | 100.0% of 123 |

## Known gaps

* u before ʡ is close to o in phonetic entries; the file writes u.
