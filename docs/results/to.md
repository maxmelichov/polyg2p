# Tongan (`to`)

Rules in `data/rules/to.rules`. The spelling with fakauʻa and toloi is phonemic. Every vowel is a syllable. The stress is on a long last
vowel, else on the penult; an acute on the last vowel (the definitive accent, `falé`) moves it. Numbers are the full forms
(`uofulu mā taha`), not the digit-by-digit reading.

Sources: Wikipedia "Tongan language"; Omniglot, numbers in Tongan.

## Scores

There is no collapse file; `lang` equals `broad`. The gold is small (37 test words).

`tools/eval_rules.py to`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_to.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ton_latn_broad | dev (137) | polyg2p | 99.3% / 0.1% | 99.3% / 0.1% |
| ton_latn_broad | test (37) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Known gaps

* The definitive accent is only read when it is written; the shift before enclitics (`fale ni`) is not made.
* `b` is read p (loans).
