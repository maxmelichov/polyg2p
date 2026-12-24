# Svan (`sva`)

Rule file `data/rules/sva.rules`. Upper Bal in the Mkhedruli of linguistic editions: ჲ `j`, ჴ `qʰ`, ჷ `ə`, უ̂ or ჳ `w`, dots for `æ œ y`, a macron for
length. **Status: indicative** (tiny gold list). Everyday spelling leaves out dots and macrons; then those differences are lost.

Stress is not described in the sources; the file puts it on the first syllable, as the two marked dev entries have it. Numerals are the
decimal ones of E. Chan's survey (V. Chirikba), the zero is the Georgian word; from 1,000,000 on the digits are read.

Sources: Wikipedia "Svan language", Wiktionary (Svan numerals).

Gold: `wikt_sva` (Wiktionary, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 35 | 68.6% | 11.1% | 94.3% | 2.0% |
| **test** | 8 | 25.0% | 40.9% | 62.5% | 13.6% |

The lang score folds the letters for the open vowels (`ɑ a`, `ɔ o`, `ɛ e`) and `χ x`, `ʁ ɣ`.
