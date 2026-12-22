# Kashmiri (`ks`)

Rule file `data/rules/ks.rules`: Perso-Arabic script with the vowel signs of the standard orthography. Palatalized consonants `ʲ`,
`ژ ژھ` = `t͡s t͡sʰ`, `ق خ غ` = `k kʰ ɡ`; `نٛ`/`ں` nasalize a long vowel and are the nasal of the next stop after a short one.
Sources: Wali & Koul 1997, Wikipedia phonology and script pages.

| WikiPron `kas_arab_broad` | n | word acc | PER |
|---|---|---|---|
| dev, notation only / with `tools/collapse_ks.py` | 537 | 88.6% / 96.5% | 3.8% / 1.2% |
| test (2026-12-22, one look), notation only / with the fold | 146 | 85.6% / **93.8%** | 4.7% / 2.0% |

The fold joins the transcribers' `ɾ`/`r`, `w`/`ʋ`, `ɪ ʊ`/`i u`, `ɑː`/`aː` and the ways to write a nasal vowel. espeak-ng has no Kashmiri voice.

Known gaps: running text often leaves the vowel signs out; the file then reads only what is written (no lexicon). No number words: the
Kashmiri numerals from 21 are irregular and no clean source was found, digits are not read. Stress is by rule and unmeasured. A gemination
mark is read as two consonants.
