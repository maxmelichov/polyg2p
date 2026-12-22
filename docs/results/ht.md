# Haitian Creole (`ht`, also `hat`)

Rule file `data/rules/ht.rules`: the official spelling, one letter or digraph for one sound. `an en on` are `ã ɛ̃ ɔ̃` before a consonant
or at the end, `r` is `ɣ`, `ui` is `ɥi`; stress is final.

Letter values and number words written from general knowledge, no source opened; checked against the dev part of hat_latn_broad.
Further reading (not consulted): Valdman, *Haitian Creole: Structure, Variation, Status, Origin* (2015). No word list is shipped.

## Score (WikiPron `hat_latn_broad`)

| split | words | broad acc / PER | lang acc / PER | espeak-ng broad | espeak-ng lang |
|---|---|---|---|---|---|
| dev | 1362 | 97.5% / 0.6% | 97.5% / 0.6% | 25.2% / 33.1% | 25.2% / 33.1% |
| test (once, 2026-12-22) | 329 | 97.3% / 0.6% | 97.3% / 0.6% | 26.1% / 31.3% | 26.1% / 31.3% |

No folds beyond notation. The espeak voice writes its own symbols for the nasal vowels and r, so part of its distance is notation.

## Known gaps

* Vowels nasalised by a following m or n in speech (*chamo* `ʃãmo`) are read as written.
* French words left in French spelling are read with Creole letter values.
