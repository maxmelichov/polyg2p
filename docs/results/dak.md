# Dakota (`dak`)

Santee-Sisseton and Yankton; built on `lkt.rules`, also reads Riggs' spelling (ć ś ź ḣ ġ ƞ ḳ ṗ ṭ). d for Lakota l, no vowel in bd, hd.

Notation: as for Lakota.

Letter values: Wikipedia "Dakota language" (table of the consonants), on top of the Lakota file; checked against the dev part of dak_wikt. The test set is small (14 words).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Dakota" (A. R. Taylor), and the Wiktionary number module:
aké- in the teens, sáŋm in 21 to 99 and after hundreds. From 1,000,000 on numbers are read in English.

## Scores

Gold: dak_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 52 | polyg2p | 73.1% / 6.5% | 92.3% / 1.8% |
| test | 14 | polyg2p | 78.6% / 4.3% | 92.9% / 1.4% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
