# Tokelauan (`tkl`)

Rules in `data/rules/tkl.rules`. `g` is ŋ; `f` is a rounded hʷ before a, o, u and ɸ before i, e; `h` is hʲ before a, o, u. Stress on a long
last vowel, else on the penult.

Sources: Wikipedia "Tokelauan language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), to 2000 (no word for a million was found: from 1,000,000 on the digits are read); Ministry for Pacific Peoples (New Zealand), *Te Gagana Tokelau Orthography Guidelines* (f, h, loans).

## Scores

The gold is small (46 test words).

`tools/eval_rules.py tkl`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_tkl.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| tkl_latn_narrow | dev (294), rules of 2026-12-22 (f h before a, ɸ before i, e) | polyg2p | 95.6% / 2.0% | 100.0% / 0.0% |
| tkl_latn_narrow | dev (294), the ministry's guide to the letter (hʷ; h before i, e) | polyg2p | 88.4% / 3.7% | 92.2% / 1.7% |
| tkl_latn_narrow | **dev (294), now** (hʷ; ɸ before i, e) | polyg2p | 90.1% / 3.3% | 93.9% / 1.3% |
| tkl_latn_narrow | test (46), rules of 2026-12-22 | polyg2p | 97.8% / 1.0% | 100.0% / 0.0% |

## Known gaps

* The gold has h for f before a (`fale`) and ɸ before i, e. The ministry's guide has hʷ before a, o, u, which the file follows, and "more so" h before i, e; taken as a rule that would make
  `fili` and `hili` one word, so ɸ stays there (Wikipedia). The difference between the figures is one source against another.
* 24 words of the basic vocabulary are read with their long vowels when they are typed without (`tools/polynesian_marks.py`), in a text without any such mark only, from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0); elsewhere they are lost.
* Stress is not scored.
