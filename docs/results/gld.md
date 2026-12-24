# Nanai (`gld`)

Rule file `data/rules/gld.rules`. Naykhin Nanai, the literary language of Russia. и is [ɪ] in words with а or о and [i] otherwise,
a vowel before a final н is nasal, д before и е ё ю я is [dʒ], х [h]. Macrons are read as long vowels. No stress mark: no source
gives a rule.
Sources: Wikipedia "Nanai language", Chan, Numeral Systems (after Avrorin 1959).
Gold: Wiktionary transcriptions (`wikt_gld`), about 100 words. They mark vowel length, which ordinary spelling does not show;
`tools/collapse_gld.py` folds it. espeak-ng has no Nanai voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev, 2026-12-23 | 81 | polyg2p | 92.6% | 1.5% | 93.8% | 1.3% |
| test (one look) | 21 | polyg2p | 57.1% | 11.7% | 71.4% | 7.8% |

A long vowel before a final н is nasal too (амба̄н `ambãː`). The dev line is from a newer extract, whose words are not all the same as those of the test line.

To check by a speaker: the stress. Known gap: vowel length (a dictionary would be needed).

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
