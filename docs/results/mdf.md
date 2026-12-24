# Moksha (`mdf`)

Rule file `data/rules/mdf.rules`. Variety: standard Moksha (Central dialect), Cyrillic. Softness is written on dentals only;
`о`, `е` outside the first syllable are [ə], final `е` [æ], `лх льх рх рьх йх` are the voiceless [l̥ l̥ʲ r̥ r̥ʲ ç], the reduced
vowel of an initial cluster (кргапарь) is restored. Stress: the first non-high vowel, else the first syllable.
Sources: Wikipedia "Moksha language" (after Raun 1988), Chan, Numeral Systems (number words).
Gold: WikiPron `mdf_cyrl_broad`, 334 words by several transcribers: a/ɑ, tʃ/tɕ and the softness of labials and velars vary
between entries of the same kind; `tools/collapse_mdf.py` folds these three,
so they are not scored. The fold for `ʃʲ` now also reaches ч and щ written with ɕ: 77.0% before that, 77.4% with it (one word, щёка). espeak-ng has no Moksha voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 265 | polyg2p | 44.2% | 14.8% | 77.4% | 4.7% |
| test (one look) | 65 | polyg2p | 44.6% | 17.0% | 78.5% | 5.2% |

Known gaps: whether final `а` is [ɑ] or [ə] and final `е` [æ] or [ə] in words of two syllables is lexical; full `о`, `е` in
the second part of compounds are read [ə].

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
