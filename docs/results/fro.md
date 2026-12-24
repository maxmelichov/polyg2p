# Old French (`fro`)

Status: indicative. Rule file `data/rules/fro.rules`: the literary language of the later 12th century in the usual edition spelling: `t͡ʃ d͡ʒ t͡s`, sounded
final consonants, diphthongs *oi* `oj`, *ei* `ej`, *ie* `jɛ`, *ue* `wɛ`, *au* `aw`, weak e `ə`, *en* as *an*, stress on the last full vowel.

Letter values checked against French Wikipedia "Ancien français" (sections "Usages" and "Synthèse"); the quality of e and o and the stress were set on the dev part.

Numbers: the Wiktionary entries (deus, treis / trois, onze, doze, quatorze, quinse, disnoef, vint, trente … seisante, setante, uitante,
nonante, cent, mil / mile), French Wiktionary for dis et set. From 1,000,000 on the digits are read.

## Score (WikiPron `fro_latn_broad`; espeak-ng has no Old French voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 534 | 41.9% / 13.5% | 73.8% / 5.8% |
| test (once, 2026-12-22) | 129 | 39.5% / 15.6% | 68.2% / 7.9% |

A reconstructed language of three centuries and many dialects: the gold itself has *chanter* with `t͡ʃ`, `ʃ` and `k`, *avoir* with `ei`, `oi`, `oɛ`.
`tools/collapse_fro.py` folds affricates with their later fricatives, the early `θ ð` with zero, vowel length, nasality and glide notation.

## Known gaps

* o is `ɔ` or `u` (*boche*) by origin, not by spelling; e in closed syllables is `ɛ`, in initial es- `e`.
* The edition's accent on final -é is needed (*bonté*); without it the word ends in `ə`.

## 2026-12-23

* *-ele* has open ɛ (*damoisele*), *ieu* is jɛw (*mieudre*), s after the prefix a- is voiceless (*asez*), *-eor* has u. Regularities of the development words, no source.
* Fold: `oi̯j` and `oj` before a vowel are one (*boiel, loial*): 73.4% without it, 73.8% with it. Whether the glide is written once or twice is not scored.
* Development words with the present fold, two thirds looked at: lang 73.8 -> 75.4%; the third kept apart: 69.5 -> 70.1%.
