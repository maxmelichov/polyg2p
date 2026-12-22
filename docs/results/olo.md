# Livvi (Olonets Karelian) (`olo`)

Rule file `data/rules/olo.rules`, built on `krl.rules`. Latin spelling of 2007. Dentals are soft before front vowels, s and n are
hard at the start of a word, softness does not spread over a cluster; final u stays. Stress on the first syllable, secondary on
later odd ones.
Sources: Wikipedia "Livvi-Karelian language", Chan, Numeral Systems (I. Pekkanen, 2007).
Gold: Wiktionary transcriptions (`wikt_olo`); entries differ on softness (`-laine` with [n] and [nʲ]), nothing is folded.
espeak-ng has no Karelian voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 225 | polyg2p | 88.0% | 2.5% | 88.0% | 2.5% |
| test (one look) | 65 | polyg2p | 83.1% | 2.9% | 83.1% | 2.9% |

Stress on dev: 99.1 % of 221 words. To check by a speaker: the word for zero, the decimal word, million.
