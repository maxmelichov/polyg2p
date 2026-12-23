# Tajik (`tg`)

Rule file `data/rules/tg.rules`: the literary standard of Tajikistan, Cyrillic script. Vowels `a ɔ u e i ɵ`, `в` is `w` after
`a` in the coda, `n` assimilates to `ŋ m`. Numbers to 10^15, symbols, a few abbreviations.
Sources: Perry, *A Tajik Persian Reference Grammar* (2005); the orthography.

| gold (WikiPron `tgk_cyrl_broad`) | n | word acc | PER |
|---|---|---|---|
| dev, notation only (`broad`) | 2 589 | 42.3% | 12.0% |
| dev, with `tools/collapse_tg.py` (`ɔ`/`o`, `w`/`v`, assimilated `n`) | 2 589 | **98.5%** | 0.3% |
| test, broad (2026-12-22, one look) | 656 | 41.0% | 12.1% |
| test, with the fold | 656 | **98.2%** | 0.4% |

espeak-ng has no Tajik voice. The whole broad/fold difference is the letter `о`: `ɔ` here and in the narrow gold, `o` in the broad.

Stress (narrow gold, 339 dev words with a mark): 326 right. Final in the word proper; the ezafe `-и`, `-ро`, `-е`, the
personal enclitics, the verb endings and the copula stay unstressed, `ме-` and `на-` take the stress in verbs.

Known gaps: Russian loans keep `ɔ` where many speakers have the Russian reduced `a` (компютер, ресторан); Russian loan
stress is known only for a few endings; `-ат` "your" is read as the noun ending; acronyms are read as words.

## 2026-12-23

`оё`, `атто`, `оло` have first-syllable stress, like `аммо`, `вале`, `зеро` before (*Таджикский язык без репетитора*, "Ударение").
