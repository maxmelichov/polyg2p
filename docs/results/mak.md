# Makassarese (`mak`)

Rules in `data/rules/mak.rules`, Latin spelling with `ʼ` or a last `k` for the glottal stop. Double consonants are long, `c`, `j` are c, ɟ. Stress on the
penult, on the third-last syllable of words with an echo syllable (`rántasaʼ`), or where an accent is written.

Sources: Wikipedia "Makasar language" (after Jukes); numbers: Wiktionary, number list for Makasar; UniNum (Ritchie et al. 2019, CC BY 4.0) (zero, juta).

## Scores

`tools/eval_rules.py mak`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_mak.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| mak_latn_broad | dev (680) | polyg2p | 94.6% / 1.4% | 97.2% / 0.5% |
| mak_latn_broad | test (152) | polyg2p | 96.1% / 1.2% | 99.3% / 0.1% |

## Known gaps

* The WikiPron gold has no stress. The possessive endings `-ku -ta -nu -na` count for the stress, as they are treated here. The person and aspect endings do not: the two-syllable ones (`-mako -pako -jako -makiʼ -pakiʼ -jakiʼ`) are recognised, not `-makang -pakang -jakang` and the forms with `-ka` (`-kakiʼ -kakang -kako`); the short ones (`-aʼ -ko -kiʼ -i -mo -pa -ja -mi -pi -ji`, the article `-a` after a vowel) look like the ends of plain words and are not.
* The Lontara script is not covered.
