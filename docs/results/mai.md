# Maithili (`mai`)

Rule file `data/rules/mai.rules`, Devanagari, standard of Madhubani and Darbhanga. Status: indicative (small gold).

* The inherent vowel `ə` is dropped at the end and in VC_CV (`हमर ɦəməɾ`, `सपना səpnaː`), kept after a final cluster with
  `j ɾ ʋ` or a nasal.
* A final short `i` or `u` moves before its consonant (`पानि paːɪn`, `अछि əɪtɕʰ`, `साधु saːʊdʱ`).
* `ए ओ ई ऊ` are short before two consonants, also when a dropped vowel made them meet (`एकरा ekɾaː`).
* `ऐ औ` = `əɪ əʊ`, `च ज` = `t͡ɕ d͡ʑ`, `श ष स` = `s`, `ण` = `n`; `ऽ` makes the vowel before it long.

Sources: en.wikipedia.org Maithili_language (read 2026-12-22): sounds, the diphthongs, final i and u moved before
their consonant. The shortening rules and the stress are general knowledge, checked only on the dev part of the gold.
Number words: AI4Bharat indic-numtowords (MIT). Symbols: Unicode CLDR; आ as in the UDHR; decimal, minus, % and ° are
the Hindi words of Unicode CLDR.

| WikiPron `mai_deva_narrow`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 109 | 65.1% / 92.7% | 7.6% / 1.7% |
| **test** (one look) | 33 | **60.6% / 75.8%** | **9.4% / 6.0%** |
| `wikt_mai` (Wiktionary, more entries), dev, scored after the file was finished | 158 | 47.5% / 66.5% | 16.9% / 12.2% |
| `wikt_mai`, test (one look), same file | 43 | 46.5% / 58.1% | 17.0% / 14.2% |

`wikt_mai` includes the names of single letters and Tirhuta letters, a script this file does not read.

The test part has 33 words, so its numbers move by 3 points a word. `lang` drops the raised schwa that the narrow gold
writes for a deleted vowel. espeak-ng has no Maithili voice. Stress follows the Hindi weight rule and is not measured.

Scored once at commit 0b81e4a; changed since: words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 92.7% -> 92.7%. Test not rerun.
