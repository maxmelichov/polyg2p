# Tundra Nenets (`yrk`)

Rule file `data/rules/yrk.rules`. Variety: Central/Eastern (initial ŋ kept), standard Cyrillic. All consonants are soft before
е ё и ю я ь; х is [h] at the start and [ɣ] between vowels, hard л is [ɫ], ʼ and ˮ are glottal stops. Stress on the first
syllable, secondary on later odd ones.
Sources: Wikipedia "Tundra Nenets language" (after Salminen 1997, Nikolaeva 2014), Chan, Numeral Systems (number words).
Gold: WikiPron `yrk_cyrl_narrow`. The standard spelling does not separate the full vowel ʌ from the reduced ə, nor short from
long и у; `tools/collapse_yrk.py` folds these two contrasts, the broad score does not. espeak-ng has no Nenets voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 223 | polyg2p | 69.5% | 7.7% | 96.4% | 0.7% |
| test (one look) | 72 | polyg2p | 68.1% | 7.2% | 93.1% | 1.3% |

Before a following word the single ʼ is [ŋ] when an obstruent follows and silent before a sonorant (Salminen, Burkova, in Russian Wikipedia
"Ненецкий язык"); ˮ is always [ʔ]. Stress is free, more often on odd syllables, and can tell words apart (тэ́ва, тэва́).

Known gaps: the reduced vowel and long и у (a dictionary would be needed; Salminen's morphological dictionary marks them),
э between [ɤ] and [æ]. The header key
`apostrophe = ʼ` (a word-final ’ is the glottal stop, not a closing quote) was added after the test look; the test was not scored
again.
