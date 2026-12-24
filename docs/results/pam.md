# Kapampangan (`pam`)

Rules in `data/rules/pam.rules`, the standard with five vowels. Stress decides the vowels: `a` is `ə` without stress, unstressed `i u`
are `ɪ ʊ` before the last syllable. The stress of 521 word forms comes from accented sentences of Tatoeba (CC BY 2.0 FR, see NOTICE);
other words get it on the last syllable after a closed penult, else on the penult. No glottal stop inside a word. The `c/qu` and `k`
spellings are both read.

Sources: Komisyon sa Wikang Filipino, "Bayung Ortograpiyang Kapampangan" (accents, tens joined with `at`); Wikipedia "Kapampangan language"; H. Kitano in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy); Wiktionary; UniNum (Ritchie et al. 2019, CC BY 4.0); Kapampangan Wikipedia (ampong, milyun); tatoeba.org.

## Scores

`tools/eval_rules.py pam`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pam.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| pam_latn_broad | dev (676) | polyg2p | 55.3% / 12.1% | 96.7% / 1.8% |
| pam_latn_broad | test (184) | polyg2p | 61.4% / 9.3% | 97.8% / 0.9% |

## Known gaps

* The stress of words outside the table, and with it `a`/`ə`: this is the whole distance between the broad and the lang score.
* The final glottal stop is written only for accented text (`mû`).
* `ai`, `au` at the end of a word are read as written (`bale`, `aldo` are spelled with e, o where the contraction is meant).
