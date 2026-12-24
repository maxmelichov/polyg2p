# Livonian (`liv`)

Rule file `data/rules/liv.rules`. Variety: Courland Livonian, standard spelling, phonemic. `ˀ` after a vowel is the broken
tone (stød). The spelling leaves it out; the file reads it when it is marked (`kǭ’dõks`) and predicts it only where it is
regular: in a short first syllable before a voiced geminate, before a voiced obstruent + consonant, and in words like kad, im.
Sources: Wikipedia "Livonian language", Wiktionary number list (number words).
Gold: WikiPron `liv_latn_broad`. The language fold covers only ŋ = n before k, g (the gold writes the phoneme). espeak-ng has
no Livonian voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 1962 | polyg2p | 84.4% | 3.3% | 86.2% | 2.9% |
| test (one look) | 522 | polyg2p | 83.7% | 3.4% | 85.2% | 3.1% |

Known gaps: the broken tone of long vowels and diphthongs (lexical, two thirds of the remaining errors); `ō` is always [ɒː],
in loans it is [oː] (rōza); `õ` at the start of a second stem of a compound.

Changed since (dev 84.4% -> 84.5% broad, 86.2% -> 86.3% lang): `ü ǖ` of the older spelling and `ȳ` had no rule and were lost (`külā`); they are y and yː
([Latvian Wikipedia, Lībiešu valoda](https://lv.wikipedia.org/wiki/Lībiešu_valoda), after Viitso).
