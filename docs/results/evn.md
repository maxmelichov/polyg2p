# Evenki (`evn`)

Rule file `data/rules/evn.rules`. Evenki of Russia, Cyrillic, literary language (Poligus). д before и е ё ю я is [dʒ], н there [ɲ],
в [β], э and е after consonants [ə]. Macrons of dictionary spelling are read as long vowels; without them only a final и and the
vowel of a word of one open syllable are long.
Sources: Wikipedia "Evenki language" (after Nedjalkov, Bulatova & Grenoble), Russian Wikipedia (number words to 100; 1000 is the
Russian word). Gold: WikiPron `evn_cyrl_broad`, which marks vowel length that the spelling does not show; `tools/collapse_evn.py`
folds the length. espeak-ng has no Evenki voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 120 | polyg2p | 53.3% | 10.2% | 94.2% | 1.4% |
| test (one look) | 25 | polyg2p | 60.0% | 7.4% | 96.0% | 0.7% |

To check by a speaker: the stress (last long vowel, else the first syllable) is a convention of this file; hundreds and thousands.
Known gap: vowel length (a dictionary would be needed).
