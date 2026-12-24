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

Stress on dev: 99.8 % of 498 words. Texts without macrons are read with short vowels.

Numbers 21 to 89 are said "x towards the next ten" (the examples of Wikipedia "Northern Mansi" go from 21 to 81); 91 to 99 are the ten and the unit
without нупыл, онтырса̄т аква (the same page after Rombandeeva 2017, p. 105).

7 and 100 are the same word, са̄т (Chan: "exactly the same numerals"). 100 is always read яныгса̄т, "big 100", so that 107 is яныгса̄т са̄т and 700
са̄тса̄т. Wikipedia "Northern Mansi" has 100 са̄т / яныгса̄т, 101 яныгса̄т аква, 111 яныгса̄т аквхуйплов, and says that ма̄нь (small) and яныг (big)
before 7 and 100 tell the two apart in one number or sentence. That part of the page has no citation of its own (Rombandeeva 2017 is cited next to
it); Chan names the same word for the same purpose. Neither shows 107 or 700.
