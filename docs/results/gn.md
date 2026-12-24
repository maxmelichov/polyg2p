# Guaraní (Paraguayan) (`gn`)

Official achegety spelling. The last vowel is stressed unless an acute accent is written; without one, a tilde on one of the last two vowels carries the stress (porãve), and the diminutive -'i is stressed.

Nasal harmony is written out: every vowel before a nasal vowel, a nasal consonant or a prenasalised stop is nasal, and so are unstressed vowels after a nasal one, up to a stressed oral vowel or a prenasalised stop (mitãme mĩtˈãmẽ, panambi pãnãmbˈi). mb nd ng are two symbols (mb, nd, ŋɡ), because ᵐ ⁿ ᵑ are not in the vocabulary. j is ʝ, gu before a vowel w, y ɨ.

Notation (`tools/collapse_gn.py`): the gold mixes phonemic and phonetic lines. Folded on both sides: predictable nasality to the left, prenasalisation written as one symbol, nasalised consonants, j as ʝ / dʒ / ɟ, x for h, gu as ɰʷ / ɡw.

Sources: Wikipedia (Guarani language, after Estigarribia 2020 and Walker 1999), E. Chan's "Numeral Systems of the World's Languages" (Numeralbank copy) and UniNum (Ritchie et al. 2019, CC BY 4.0) (the Paraguayan numerals pa, sa, su, sua).

Known gaps: Spanish names keep oral vowels in part of the gold (Amérika), the rules nasalise them; nasal spread across compound boundaries (ñe'ãkuaaty) is a matter of speaker and tempo.

## Scores

Gold: gug_latn_broad gug_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 329 | polyg2p | 52.6% / 17.1% | 84.2% / 3.9% |
| dev | 329 | espeak | 25.8% / 29.7% | 34.0% / 22.1% |
| test | 93 | polyg2p | 51.6% / 21.3% | 80.6% / 5.8% |
| test | 93 | espeak | 24.7% / 33.4% | 29.0% / 26.8% |

## 2026-12-23

* Nasality spreads to the right from the stressed vowel only (en.wikipedia.org "Guarani language", Nasal harmony: "If a stressed syllable is nasal"; es.wikipedia.org "Alfabeto guaraní": only stressed nasal vowels are written as nasal), so the oral second part of a compound stays oral (`ñe'ẽryru ɲẽʔẽɾɨɾˈu`, `ñohẽjehe'a`).
* Fold: the vowel right after `m n ñ` is nasal by rule (an oral one follows `mb nd ng`), the second part of a diphthong is i or j, `ᵈj` is ʝ.
* Development words 84.2% -> 91.8% (214 looked at 83.2 -> 91.6, 115 not looked at 86.1 -> 92.2); the fold alone gives 90.2 and 89.6, the rule the rest. Left: Spanish names with oral vowels, `-nguéra` (ŋɡʷ or ŋʷ).
* The codes `gui` (Eastern Bolivian) and `gun` (Mbyá) are no longer read by this file: they are other languages with spellings of their own.
