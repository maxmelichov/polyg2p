# Laz (`lzz`)

Rule file `data/rules/lzz.rules`. Reads both alphabets: Mkhedruli (Georgia) and the Latin alphabet of Turkey (c ç ç̌ ğ ǩ p̌ q ş ť ž ʒ ǯ, also with
apostrophes, k' p' t', and the digraphs dz dj gh sh). The Latin letters are first turned into Mkhedruli, so English words in a Laz text
are read as Laz. Vowels `ɑ ɛ ɔ`, ejectives `kʼ tʼ pʼ tsʼ tʃʼ`, aspirates `kʰ tʰ pʰ`; the aspiration of `ts tʃ` is not marked.

Stress is on the last syllable but one; in the dev words that mark it 208 of 213 agree. Verbs with a preverb or a negation have it
earlier. Dialects without r between vowels are not covered.

Sources: Wikipedia "Laz language", Russian "Лазский язык"; numerals: Omniglot, E. Chan's survey, Tatoeba.

WikiPron `lzz_geor_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 206 | 60.2% | 7.9% | 94.2% | 1.3% |
| **test** | 58 | **72.4%** | 5.6% | **94.8%** | 1.2% |

The lang score folds `r ɾ ɹ`, voiceless `m̥ n̥` before a consonant, `ŋ` and `kʲ`, which only some entries write.
