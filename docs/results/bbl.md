# Bats (`bbl`)

Rule file `data/rules/bbl.rules`. The language has no official spelling; the file reads the Mkhedruli transcription of the dictionaries (Kadagidze
1984 and later): ჼ nasal vowel, ჴ `q`, ჸ `ʔ`, ჵ `ʡ`, ჺ `ʕ`, ლʼ `ɬ`, ჰʼ `ħ`, doubled letters (or ჾ) for strong consonants. The last vowel of
longer words is ultra-short, except ა: `ĕ ĭ ŏ ŭ`. Stress is initial; 79 of the 83 dev words that mark it agree (the other four are
stressed on the last vowel, which is then full: აბნო).

Not written: long vowels (few words). Aspiration is left out, as in the Chechen file.

Numerals: native up to 199 (E. Chan's survey); no source for larger ones, which are read digit by digit.

Sources: Wikipedia "Bats language", Russian "Бацбийский язык".

WikiPron `bbl_geor_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 325 | 79.7% | 4.7% | 95.4% | 1.1% |
| **test** | 92 | **75.0%** | 7.3% | **92.4%** | 2.2% |

The lang score folds `v ʋ`, `r ɾ`, the breve of the ultra-short vowels and `j`~`i̯` in diphthongs.
