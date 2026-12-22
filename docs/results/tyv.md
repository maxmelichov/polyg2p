# Tuvan (`tyv`)

Rule file `data/rules/tyv.rules`: standard Tuvan in Cyrillic. Initial б д = `p t`, п т = `pʰ tʰ`; `q ʁ χ` in back words against
`k ɣ x` in front ones; г is a stop after a consonant (`ɡ`, back `ɢ`); ъ is the low creaky accent (аът `a̰t`); final stress.

Gold: WikiPron `tyv_cyrl_broad` + `tyv_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 410 | 24.1% / 31.4% | 93.7% / 1.8% |
| test | 111 | 13.5% / 37.3% | 87.4% / 3.2% |

Broad is low because most entries write lax vowels (ɪ ʏ ʊ ɛ ɔ ɐ) and r; the fold (`tools/collapse_tyv.py`) also drops
aspiration, the voicing of initial б д, uvular against velar, and the pitch accent, which a few entries mark. What the lang score
measures is therefore the segments, not those allophones.

Known gaps: the pitch accent where the spelling has no ъ; ч after a nasal is voiced in part of the gold and not here.
