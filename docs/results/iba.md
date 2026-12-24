# Iban (`iba`)

Rules in `data/rules/iba.rules`, Sarawak spelling. `ch` is t͡ʃ, `e` ə; i and u before a last `ng`, `k` are iə, uə. Stress on the penult.

Sources: Wikipedia "Iban language"; E. Chan, "Numeral Systems of the World's Languages", "Iban" (to 2000). 0 is the Malay word;
no Iban source for a million was found, so the digits are read from 1,000,000 on.

## Scores

`tools/eval_rules.py iba`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_iba.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| iba_latn_broad | dev (449) | polyg2p | 50.1% / 11.6% | 88.4% / 2.9% |
| iba_latn_broad | test (122) | polyg2p | 45.9% / 12.8% | 84.4% / 3.8% |

## Known gaps

* The spelling does not write the glottal stop after a last vowel (`aka` akaʔ): about 60% of the words in the gold have it. The file leaves it
  out, `broad` counts that as an error and `lang` does not.
* `e` for e (mostly loans) and the glide before a last consonant after a (`petang` pəteaŋ) are not written.
