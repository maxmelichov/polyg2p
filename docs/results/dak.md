# Dakota (`dak`)

Santee-Sisseton and Yankton; built on `lkt.rules`, also reads Riggs' spelling (ć ś ź ḣ ġ ƞ ḳ ṗ ṭ). d for Lakota l, no vowel in bd, hd.

Notation: as for Lakota. Numbers: Lakota pattern with the Dakota 8 and 9; the word for a million is doubtful.

Letter values written from general knowledge on top of the Lakota file, no source on Dakota opened; checked against the dev part of
dak_wikt. Further reading (not consulted): Riggs, Dakota Grammar. The test set is small (14 words).

## Scores

Gold: dak_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 52 | polyg2p | 73.1% / 6.5% | 92.3% / 1.8% |
| test | 14 | polyg2p | 78.6% / 4.3% | 92.9% / 1.4% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
