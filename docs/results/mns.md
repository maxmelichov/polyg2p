# Northern Mansi (`mns`)

Rule file `data/rules/mns.rules`. Sosva Mansi, the literary language, Cyrillic with macrons for long vowels. т л н are soft and с
is [ɕ] before и е ё ю я ь, кв [kʷ], г [ɣ], х [x]; ы is [i], [ɪ] before г, or the reduced [ə]; у before м and п of later syllables is
[ɞ]. Stress on the first syllable, secondary on every later odd one.
Sources: Wikipedia "Northern Mansi" (after Kálmán 1989, Honti 1998), Russian Wikipedia "Мансийский язык" (stress, after
Rombandeeva 1989), Chan, Numeral Systems (S. Pawlas).
Gold: Wiktionary transcriptions (`wikt_mns-nor`), many with the variants [x χ] and [w β]; no language fold. espeak-ng has no Mansi
voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 674 | polyg2p | 91.1% | 1.8% | 91.1% | 1.8% |
| test (one look) | 177 | polyg2p | 88.7% | 2.6% | 88.7% | 2.6% |

Stress on dev: 99.8 % of 498 words. Numbers 21 to 99 are said "x towards the next ten"; the source shows it for 21 to 29, the file
applies it to all tens. Texts without macrons are read with short vowels.
