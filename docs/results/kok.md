# Konkani (`kok`)

Rule file `data/rules/kok.rules`, the Goan written norm in Devanagari.

* Inherent `ə` dropped at the end and in VC_CV, also after a nasal with its stop (`चंदनी`), and between `j` and a last
  consonant (`भयण bʱəjɳ`).
* `च ज झ` = `t͡s d͡z d͡zʱ`, but `t͡ʃ d͡ʒ d͡ʒʱ` before `i e j`; `फ` = `f`; `म्ह न्ह ल्ह व्ह` are aspirated sonorants;
  `ŋɡ` after a vowel is `ŋ` (`आंगण`).
* `ए ओ` write a close and an open vowel each. The file reads the endings `-ो -ें` open and the rest close.

Sources: en.wikipedia.org Konkani_phonology (read 2026-12-22): sounds, the two series of affricates, no phonemic
stress. Which e and o are open, and the length written here as in the gold, are checked only on its dev part. Number
words: AI4Bharat indic-numtowords (MIT). Symbols: Unicode CLDR; आनी as in Wiktionary; decimal and minus are the words
CLDR has for Marathi.

| WikiPron `kok_deva_narrow`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 528 | 70.1% / 89.6% | 7.7% / 2.7% |
| **test** (one look) | 164 | **67.7% / 82.3%** | **8.2% / 4.3%** |
| espeak-ng `kok`, test | 164 | 0.0% / 0.0% | 206% / 190% |

`lang` (`tools/collapse_kok.py`) folds what the letters cannot tell: `e/ɛ`, `o/ɔ`, and `ts/tʃ`, `dz/dʒ` before back vowels,
which differ between native words and loans. On the second list, `kok_deva_broad` (173 rows that mix Hindu, Christian and
Karwar pronunciations), dev is 30.6% / 57.7%; it was not used for the rules.

The espeak-ng `kok` voice of this build spells vowel signs out as letter names, hence its score.

Abbreviations (`डॉ. प्रो. कं. प्रा.लि. कि.मी. से.मि. कि.ग्रा. ग्रॅ.`): Konkani Style Guide of Microsoft, 2017, 3.1.1 (added 2026-12-23; the word score does not change).

Known gaps: open and close `e o` inside a word, and `t͡ʃ d͡ʒ` in loans, need a word list.

Scored once at commit 66d08ff; changed since: words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 89.6% -> 89.6%. Test not rerun.
