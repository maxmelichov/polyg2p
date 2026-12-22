# Sidamo (`sid`)

Rule file `data/rules/sid.rules`: the official Latin alphabet, phonemic (`c` t͡ʃʼ, `q` kʼ, `x` tʼ, `ph` pʼ, `dh` ɗ, `ʼ` ʔ, double letters long).
Stress on the last syllable but one, on the last if its vowel is long: right in all 234 stressed dev words of Wiktionary.

Gold: WikiPron `sid_latn_broad`. `tools/collapse_sid.py` folds the two notations of a long consonant and of long r.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 234 | 90.2% / 3.4% | 98.3% / 0.6% |
| **test** (one look) | 63 | 84.1% / 4.5% | **95.2% / 0.9%** |

Numbers are not read: no source for the number words was found. No espeak voice.
