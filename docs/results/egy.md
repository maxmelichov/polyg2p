# Egyptian, Egyptological pronunciation (`egy`)

Rule file `data/rules/egy.rules`, for transliterated Egyptian (`nfr`, `ḥtp-dj-nsw`, `nfr.t`). The hieroglyphs do not write vowels, so
this is a reading convention, not a reconstruction: `ꜣ ꜥ` ɑ ɑː, `j y` i iː, `w` uː (w at the start of a word),
`ḥ` h, `ẖ` ç, `ḫ` x, `q` k, and ɛ between the other consonants, one syllable at a time from the end (`nḫnt` nɛxnɛt). The convention has
no stress and none is written; no number words. Letter values written from general knowledge, no source opened; checked against the dev
part of egy_latn_broad. Further reading (not consulted): Gardiner, *Egyptian Grammar*.

| WikiPron `egy_latn_broad`, 2026-12-22 | n | word acc | PER |
|---|---|---|---|
| dev | 1,765 | 91.9% | 2.2% |
| **test** (one look) | 420 | **92.6%** | **2.0%** |

The gold mixes this convention with reconstructions of older stages; a word counts when any listed variant matches. The misses are
places where the ɛ depends on the morphology (`stpt` sɛtɛpɛt, `snfj` with the causative prefix). No espeak voice.
