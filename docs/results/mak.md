# Makassarese (`mak`)

Rules in `data/rules/mak.rules`, Latin spelling with `ʼ` or a last `k` for the glottal stop. Double consonants are long, `c`, `j` are c, ɟ. Stress on the
penult, on the third-last syllable of words with an echo syllable (`rántasaʼ`), or where an accent is written.

Sources: Wikipedia "Makasar language" (after Jukes); Omniglot, numbers in Makassarese.

## Scores

`tools/eval_rules.py mak`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_mak.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| mak_latn_broad | dev (680) | polyg2p | 94.6% / 1.4% | 97.2% / 0.5% |
| mak_latn_broad | test (152) | polyg2p | 96.1% / 1.2% | 99.3% / 0.1% |

## Known gaps

* The WikiPron gold has no stress. Clitics that do not count for the stress (`-ki`, `-ku`, `-ta`) are not recognised.
* The Lontara script is not covered.
