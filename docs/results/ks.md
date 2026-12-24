# Kashmiri (`ks`)

Rule file `data/rules/ks.rules`: Perso-Arabic script with the vowel signs of the standard orthography. Palatalized consonants `ʲ`,
`ژ ژھ` = `t͡s t͡sʰ`, `ق خ غ` = `k kʰ ɡ`; `نٛ`/`ں` nasalize a long vowel and are the nasal of the next stop after a short one.
Sources: Wali & Koul 1997, Wikipedia phonology and script pages.

| WikiPron `kas_arab_broad` | n | word acc | PER |
|---|---|---|---|
| dev, notation only / with `tools/collapse_ks.py` | 537 | 88.4% / 96.5% | 3.9% / 1.2% |
| test (2026-12-22, one look), notation only / with the fold | 146 | 85.6% / **93.8%** | 4.7% / 2.0% |
| `kas_deva_broad`, dev, notation only / with the fold | 118 | 86.4% / 95.8% | 4.8% / 1.9% |

The Devanagari rules are new (2026-12-23) and were written on these 118 words, so their score says how well the rules cover the list, not how they do on unseen words; the test
part (24 words) is not scored. Before that Devanagari was not read by this file.

Devanagari is read too, in the spellings of 2002 (`ॲ ऑ`, `व्व`) and 2009 (`ॳ ॴ ॵ`): Wikipedia "Kashmiri language" for the letters, Hindi Wikipedia "कश्मीरी भाषा" for the last
inherent vowel, which is not said; its loss between VC and CV is by the Hindi pattern.

The fold joins the transcribers' `ɾ`/`r`, `w`/`ʋ`, `ɪ ʊ`/`i u`, `ɑː`/`aː` and the ways to write a nasal vowel. espeak-ng has no Kashmiri voice.

Known gaps: running text often leaves the vowel signs out; the file then reads only what is written (no lexicon). Numbers 0 to 99 are the vowelled number
list of Wiktionary, which agrees with O. N. Koul in E. Chan, "Numeral Systems of the World's Languages", for 1 to 30 and the tens. Stress is by rule and unmeasured. A gemination
mark is read as two consonants.
