# Central Atlas Tamazight (`tzm`)

Rule file `data/rules/tzm.rules`: Tifinagh read as in the Middle Atlas: single `ⴱ ⴷ ⴳ ⴽ ⵜ` are `β ð ʝ ç θ`, the unwritten vowel `ə` opens
clusters from the end of the word (`ⵍⴱⵃⵔ` ləβħər), emphasis spreads, `ⵛⵛ ⵊⵊ ⵖⵖ` are `t͡ʃ d͡ʒ qː`. Numbers from four up are the Arabic
ones, as Wikipedia, Central Atlas Tamazight, says (after Abdel-Massih 1971 and Penchoen 1973); their Tifinagh spelling is ours.

Gold: WikiPron `tzm_tfng_narrow` (Ayt Ndhir, several entries per word). `tools/collapse_tzm.py` folds the diacritics of height,
syllabic consonants (`l̩` = `əl`), the vowel colours, and final length that one editor drops.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 532 | 71.8% / 12.4% | 94.7% / 1.4% |
| **test** (first look) | 126 | 72.2% / 13.7% | **98.4% / 0.4%** |

The test words have a second row in `tests/locked/LOOKS.tsv` from the same day, broad 65.1% / 17.2%, lang 99.2% / 0.4%, by other rules than
the present file, whose dev score belongs to the first row. The words count as dev from now on.

Against the phonemic gold (`tzm_tfng_broad`) use `zgh`. No espeak voice. Latin spelling is not read by this file.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Central Atlas Tamazight" (M. Ennaji), and Wikipedia "Central
Atlas Tamazight grammar", section Numerals: Berber 1 and 2, Arabic words above.

