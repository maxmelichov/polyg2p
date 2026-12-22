# Maithili (`mai`)

Rule file `data/rules/mai.rules`, Devanagari, standard of Madhubani and Darbhanga. Status: indicative (small gold).

* The inherent vowel `ə` is dropped at the end and in VC_CV (`हमर ɦəməɾ`, `सपना səpnaː`), kept after a final cluster with
  `j ɾ ʋ` or a nasal.
* A final short `i` or `u` moves before its consonant (`पानि paːɪn`, `अछि əɪtɕʰ`, `साधु saːʊdʱ`).
* `ए ओ ई ऊ` are short before two consonants, also when a dropped vowel made them meet (`एकरा ekɾaː`).
* `ऐ औ` = `əɪ əʊ`, `च ज` = `t͡ɕ d͡ʑ`, `श ष स` = `s`, `ण` = `n`; `ऽ` makes the vowel before it long.

Sources: Yadav 1984 and 1996, Jha 1958. Number words: AI4Bharat indic-numtowords (MIT).

| WikiPron `mai_deva_narrow`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 109 | 65.1% / 92.7% | 7.6% / 1.7% |
| **test** (one look) | 33 | **60.6% / 75.8%** | **9.4% / 6.0%** |

The test part has 33 words, so its numbers move by 3 points a word. `lang` drops the raised schwa that the narrow gold
writes for a deleted vowel. espeak-ng has no Maithili voice. Stress follows the Hindi weight rule and is not measured.
