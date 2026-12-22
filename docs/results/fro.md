# Old French (`fro`)

Status: indicative. Rule file `data/rules/fro.rules`: the literary language of the later 12th century in the usual edition spelling: `t͡ʃ d͡ʒ t͡s`, sounded
final consonants, diphthongs *oi* `oj`, *ei* `ej`, *ie* `jɛ`, *ue* `wɛ`, *au* `aw`, weak e `ə`, *en* as *an*, stress on the last full vowel.

Letter values written from general knowledge, no source opened; checked against the dev part of fro_latn_broad.

Numbers: the Wiktionary entries (deus, treis / trois, onze, doze, quatorze, quinse, disnoef, vint, trente … seisante, setante, uitante,
nonante, cent, mil / mile), French Wiktionary for dis et set. From 1,000,000 on the digits are read.

## Score (WikiPron `fro_latn_broad`; espeak-ng has no Old French voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 534 | 41.6% / 13.6% | 72.1% / 6.1% |
| test (once, 2026-12-22) | 129 | 39.5% / 15.6% | 68.2% / 7.9% |

A reconstructed language of three centuries and many dialects: the gold itself has *chanter* with `t͡ʃ`, `ʃ` and `k`, *avoir* with `ei`, `oi`, `oɛ`.
`tools/collapse_fro.py` folds affricates with their later fricatives, the early `θ ð` with zero, vowel length, nasality and glide notation.

## Known gaps

* o is `ɔ` or `u` (*boche*) by origin, not by spelling; e in closed syllables is `ɛ`, in initial es- `e`.
* The edition's accent on final -é is needed (*bonté*); without it the word ends in `ə`.
