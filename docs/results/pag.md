# Pangasinan (`pag`)

Rules in `data/rules/pag.rules`. `e` is `ɨ` in native words and `e` in Spanish loans; the file tells them apart by the letters around
it, or by the `ë` of the national spelling (`sakëy`). `i u` before a vowel are glides. Stress is written on the penult: it is lexical and not in the spelling. The gold is small (229
words, half of them surnames).

Sources: Komisyon sa Wikang Filipino, "Ortograpiya na Salítan Pangasinan"; Wikipedia "Pangasinan language"; R. Barlaan in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy; numbers and their stress); Wiktionary; UniNum (Ritchie et al. 2019, CC BY 4.0); Pangasinan Wikipedia (milyon).

## Scores

`tools/eval_rules.py pag`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pag.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| pag_latn_broad | dev (186) | polyg2p | 71.5% / 5.4% | 93.0% / 1.5% |
| pag_latn_broad | test (41) | polyg2p | 61.0% / 8.6% | 78.0% / 5.3% |

## Known gaps

* `e` in loans and surnames that the rules do not recognise; the stress of most words.

2026-12-23: the numerals 1 to 10 have the stress on the last syllable (`talˈo`, `samplˈo`; R. Barlaan in E. Chan, "Numeral Systems of the World's Languages", Numeralbank copy), units keep the Spanish e (`3 km` kilomˈetɾo), and so does `-ente`
(`presidente`). In the table the development row is of today, the test row of 2026-12-22. The native contexts of `e` now go before the Spanish ones (*muelag, kiew, eras*): 90.9% -> 93.0%, four of 186 words.
