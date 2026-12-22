# Central Bikol (`bcl`, also `bik`)

Rules in `data/rules/bcl.rules`, the Naga standard (h is kept; Legazpi drops it). Glottal stop before a first vowel, between vowels and
for a hyphen before a vowel; `ly` is `ʎ`, `ts` `tʃ`, `dy` `dʒ` in loans. Native numbers with the linkers `-ng`, `na` and `may`.

Sources: Wikipedia "Central Bikol"; omniglot.com numbers page (after Mintz 2004).

## Scores

`tools/eval_rules.py bcl`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bcl.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| bcl_latn_broad | dev (3862) | polyg2p | 83.9% / 2.6% | 95.8% / 0.7% |
| bcl_latn_broad | test (931) | polyg2p | 84.1% / 2.6% | 96.0% / 0.7% |

## Known gaps

* The final glottal stop, the one before a consonant (`hibog` hiʔboɡ) and the stress: not in the spelling.
