# Central Nahuatl (`nhn`)

Built on `nci.rules`; reads both the traditional spelling and the modern one (k, kw, w or u, s, ts). h is the glottal stop, j the fricative.

Notation: as for nci; the gold has vowel length, the spelling does not. Part of the gold entries transcribe another spelling of the word (tochi t o t ʃ t i).

Sources: as for nci, and Spanish Wikipedia "Náhuatl de la Sierra Norte de Puebla" (k and w of the school spelling); checked against the dev part of nhn_latn_broad.

## Scores

Gold: nhn_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 146 | polyg2p | 24.0% / 18.8% | 85.6% / 3.2% |
| test | 39 | polyg2p | 28.2% / 19.1% | 79.5% / 4.8% |
