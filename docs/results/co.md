# Corsican (`co`, also `cos`)

Status: indicative. Rule file `data/rules/co.rules`: northern (Cismontane) spelling and forms, without the regional voicing of single stops
between vowels (*capu* `kˈapu`, not `kˈabu`). `c ɟ ʎ ɲ ʒ` for chj ghj gli gn sgi, long consonants `Cː`, `ʦ` / `ʣ` for z.

Sources: Wikipedia "Corsican language" and "Help:IPA/Corsican".

Numbers: 0 to 100, 1000 and the powers of ten to 10¹¹ from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy);
200 and 2000 as in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Corsican" (duiecentu, duiemila).

## Score (WikiPron `cos_latn_broad`; espeak-ng has no Corsican voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 349 | 33.5% / 21.5% | 69.1% / 7.4% |
| test (once, 2026-12-22) | 110 | 37.3% / 20.2% | 71.8% / 6.2% |

The gold is small and mixes northern, southern and Gallurese entries, with and without the voicing of stops, and marks e/ɛ and o/ɔ without
a visible system (the same suffix occurs with both). With e/ɛ and o/ɔ counted as the same, 88% of the dev words are right.
`tools/collapse_co.py` folds nasalised vowels, the notation of the palatals and long consonants.

## Known gaps

* Quality of e and o: a few contexts only.
* Stress off the penult is not written; it is taken from the endings (*-ulu -icu -imu -ici -enu*) and a few listed words.
