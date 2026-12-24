# Laz (`lzz`)

Rule file `data/rules/lzz.rules`. Reads both alphabets: Mkhedruli (Georgia) and the Latin alphabet of Turkey (c ç ç̌ ğ ǩ p̌ q ş ť ž ʒ ǯ, also with
apostrophes, k' p' t', and the digraphs dz dj gh sh). The Latin letters are first turned into Mkhedruli, so English words in a Laz text
are read as Laz. `ts ts'` and the letter `з` are ც წ, as in the letter table of the Georgian Wikipedia ("ლაზური ენა"). Vowels `ɑ ɛ ɔ`, ejectives `kʼ tʼ pʼ tsʼ tʃʼ`, aspirates `kʰ tʰ pʰ`; the aspiration of `ts tʃ` is not marked.

Stress is on the last syllable but one; in the dev words that mark it 208 of 213 agree. Verbs with a preverb or a negation have it
earlier. Dialects without r between vowels are not covered.

Sources: Wikipedia "Laz language", Russian "Лазский язык"; numerals: Wikipedia "Laz grammar", E. Chan's survey
(Numeralbank copy), Tatoeba. 0 is the Georgian word; no word for a million was found, so the digits are read from 1,000,000 on.

WikiPron `lzz_geor_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 206 | 60.2% | 7.9% | 94.2% | 1.3% |
| **test** | 58 | **72.4%** | 5.6% | **94.8%** | 1.2% |

The lang score folds `r ɾ ɹ`, voiceless `m̥ n̥` before a consonant, `ŋ` and `kʲ`, which only some entries write.
