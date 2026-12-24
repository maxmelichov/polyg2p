# Aleut (`ale`)

Rule file `data/rules/ale.rules`. Unangam tunuu in Bergsland's Roman spelling with Atkan sound values: x̂ [χ], ĝ [ʁ], g [ɣ], d [ð]
([d] at the start of a word), hy [ç], h before a nasal or l stays [h]. Primary stress on the first syllable (the more common place
in Atkan; it moves with vowel length and sentence rhythm, Eastern Aleut prefers the last syllable but one).
Sources: Wikipedia "Aleut language" (after Bergsland), Chan, Numeral Systems (O. Mudrak; numbers up to 999, no source for
thousands).
Gold: WikiPron `ale_latn_broad`, small, one speaker of Wiktionary, partly letter names; no stress marks. espeak-ng has no Aleut voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 102 | polyg2p | 94.1% | 1.8% | 94.1% | 1.8% |
| test (one look) | 16 | polyg2p | 93.8% | 1.3% | 93.8% | 1.3% |

The Cyrillic alphabet of the Commander Islands (1983) is read through the letter table of Russian Wikipedia, "Алеутская письменность".

Known gaps: the lowering of vowels next to uvulars is not written; stress is a rule of thumb; numbers from 1000 on.
