# Nanai (`gld`)

Rule file `data/rules/gld.rules`. Naykhin Nanai, the literary language of Russia. и is [ɪ] in words with а or о and [i] otherwise,
a vowel before a final н is nasal, д before и е ё ю я is [dʒ], х [h]. Macrons are read as long vowels. No stress mark: no source
gives a rule.
Sources: Wikipedia "Nanai language", Chan, Numeral Systems (after Avrorin 1959).
Gold: Wiktionary transcriptions (`wikt_gld`), about 100 words. They mark vowel length, which ordinary spelling does not show;
`tools/collapse_gld.py` folds it. espeak-ng has no Nanai voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 79 | polyg2p | 77.2% | 5.6% | 93.7% | 1.6% |
| test (one look) | 21 | polyg2p | 57.1% | 11.7% | 71.4% | 7.8% |

To check by a speaker: the stress. Known gap: vowel length (a dictionary would be needed).
