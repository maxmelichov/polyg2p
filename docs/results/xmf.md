# Mingrelian (`xmf`)

Rule file `data/rules/xmf.rules`. Mkhedruli with ჸ `ʔ`, ჷ `ə`, ჲ `j`. The spelling is phonemic: one letter, one sound. Vowels are written
`ɑ ɛ ɔ`, ejectives `kʼ tʼ pʼ qʼ tsʼ tʃʼ`, aspirates `kʰ tʰ pʰ`; the aspiration of `ts tʃ` is not marked. **Status: indicative** (small
gold list).

Not written: stress, weak as in Georgian: third syllable from the end, in shorter words the first. All 19 dev words that mark it
agree. Numerals are the native ones (base 20), 1000 ვითოში as in the Mingrelian Wikipedia.

Sources: Wikipedia "Mingrelian language", Russian "Мегрельский язык"; numerals: E. Chan's survey (Numeralbank copy), Wikipedia "Laz
grammar" (table with Mingrelian), Mingrelian Wikipedia (0, 1000, a million).

Gold: `wikt_xmf` (Wiktionary, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 37 | 37.8% | 22.4% | 89.2% | 2.4% |
| **test** | 8 | 75.0% | 12.2% | 100.0% | 0.0% |

The lang score folds the letters for one vowel (`a ɑ`, `e ɛ`, `o ɔ`), `x χ`, `r ɾ` and narrow marks.
