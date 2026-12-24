# Kildin Sámi (`sjd`)

Rule file `data/rules/sjd.rules`. Variety: Kildin Sámi in the 1985 Cyrillic spelling with the extra letters ҋ ӎ ӊ ҏ ӆ һ ӈ ҍ ӭ and
macrons. A doubled consonant is long (`Cː`), е̄ and я̄ are diphthongs, `h` before a stop is preaspiration.
The letters ј (1982) and ʼ (1987) and ӓ of the other versions of the alphabet are read (Russian Wikipedia "Саамская письменность").
Sources: Wikipedia "Kildin Sámi", "Kildin Sámi orthography", Wiktionary number list (number words).
Gold: WikiPron `sjd_cyrl_broad`; no language fold. espeak-ng has no Kildin Sámi voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 609 | polyg2p | 88.3% | 3.2% | 88.3% | 3.2% |
| test (one look) | 149 | polyg2p | 87.2% | 3.4% | 87.2% | 3.4% |

Known gaps: how far softness spreads over a final cluster (`ӈӈьк`) differs from entry to entry in the gold; texts that leave out
macrons, һ or ҋ are read without the length and the voicelessness they mark.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

The tens and hundreds are written without a hyphen, so that they have one stress.
