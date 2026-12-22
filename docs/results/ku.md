# Kurmanji Kurdish (`ku`)

Rule file `data/rules/ku.rules`: Hawar Latin alphabet. `a ê î o û` long, `e i u` = `ɛ ɪ ʊ`, `xw` = `xʷ`, `r` tap, initial and `rr` trill,
`ħ` only in heft / heşt (seven, eight). Numbers, symbols, letter names. Sources: Bedirxan & Lescot 1970, Thackston *Kurmanji Kurdish*.

| WikiPron `kmr_latn_broad`, words sha256 % 5 | n | word acc | PER | espeak-ng `ku` |
|---|---|---|---|---|
| dev, notation only | 1 723 | 91.9% | 1.7% | 9.1% / 33.7% (other vowel symbols) |
| dev, with `tools/collapse_ku.py` (`ŋ`/`n`, `xʷ`/`xw`) | 1 723 | 94.7% | 1.0% | |
| dev, espeak's vowel symbols folded for both | 1 723 | **95.4%** | 0.9% | 89.0% / 3.4% |
| test, notation only (2026-12-22, one look) | 428 | 94.2% | 1.3% | 8.9% / 31.9% |
| test, with the fold | 428 | 96.5% | 0.7% | 9.6% / 30.7% |
| test, espeak's vowel symbols folded for both | 428 | **96.7%** | 0.6% | 91.1% / 2.2% |

Stress is by rule (last syllable; ezafe `-ê -a -ên` and the article `-ek` unstressed; `bi-`, `na-`, `ne-` of the verb stressed); the gold
has no stress marks, so it is not measured. An `-a` or `-ê` that belongs to the stem needs `[words]` (xwedê, bira, çima ...).

Known gaps: the spelling does not show the unaspirated `p t k ç`, the emphatics and `ʕ ħ` of Arabic loans, and the file does not guess them.
