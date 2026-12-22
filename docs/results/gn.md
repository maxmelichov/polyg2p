# Guaraní (Paraguayan) (`gn`)

Official achegety spelling. The last vowel is stressed unless an acute accent is written; without one, a tilde on one of the last two vowels carries the stress (porãve), and the diminutive -'i is stressed.

Nasal harmony is written out: every vowel before a nasal vowel, a nasal consonant or a prenasalised stop is nasal, and so are unstressed vowels after a nasal one, up to a stressed oral vowel or a prenasalised stop (mitãme mĩtˈãmẽ, panambi pãnãmbˈi). mb nd ng are two symbols (mb, nd, ŋɡ), because ᵐ ⁿ ᵑ are not in the vocabulary. j is ʝ, gu before a vowel w, y ɨ.

Notation (`tools/collapse_gn.py`): the gold mixes phonemic and phonetic lines. Folded on both sides: predictable nasality to the left, prenasalisation written as one symbol, nasalised consonants, j as ʝ / dʒ / ɟ, x for h, gu as ɰʷ / ɡw.

Sources: Wikipedia (Guarani language, Guarani alphabet), Estigarribia, A Grammar of Paraguayan Guarani (UCL Press 2020), Walker 1999. Numbers: the official Paraguayan numerals (pa, sa, su, sua).

Known gaps: Spanish names keep oral vowels in part of the gold (Amérika), the rules nasalise them; nasal spread across compound boundaries (ñe'ãkuaaty) is a matter of speaker and tempo.

## Scores

Gold: gug_latn_broad gug_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 329 | polyg2p | 52.6% / 17.1% | 84.2% / 3.9% |
| dev | 329 | espeak | 25.8% / 29.7% | 34.0% / 22.1% |
| test | 93 | polyg2p | 51.6% / 21.3% | 80.6% / 5.8% |
| test | 93 | espeak | 24.7% / 33.4% | 29.0% / 26.8% |
