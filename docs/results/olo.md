# Livvi (Olonets Karelian) (`olo`)

Rule file `data/rules/olo.rules`, built on `krl.rules`. Latin spelling of 2007. Dentals are soft before front vowels, s and n are
hard at the start of a word, softness does not spread over a cluster; `r` is soft before every front vowel and `z` is not one of the soft
consonants; final u stays. Stress on the first syllable, secondary on
later odd ones.
Sources: Russian Wikipedia "Ливвиковское наречие" (after Zharinova 2012: which consonants are soft, stress), Finnish "Livvinkarjala" (after Pyöli 2011);
Wikipedia "Livvi-Karelian language", Chan, Numeral Systems (I. Pekkanen, 2007).
Gold: Wiktionary transcriptions (`wikt_olo`); entries differ on softness (`-laine` with [n] and [nʲ]), nothing is folded.
espeak-ng has no Karelian voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 225 | polyg2p | 88.0% | 2.5% | 88.0% | 2.5% |
| test (one look) | 65 | polyg2p | 83.1% | 2.9% | 83.1% | 2.9% |

Stress on dev: 99.1 % of 221 words. To check by a speaker: the word for zero, the decimal word, million.
After the change of r and z (2026-12-23) WikiPron `olo_latn_broad`, development part (215 words): 88.8 %, 2.3 % phone errors, as before.
