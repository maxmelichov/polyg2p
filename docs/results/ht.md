# Haitian Creole (`ht`, also `hat`)

Rule file `data/rules/ht.rules`: the official spelling, one letter or digraph for one sound. `an en on` are `ã ɛ̃ ɔ̃` before a consonant
or at the end, `r` is `ɣ`, `ui` is `ɥi`; stress is final. y between or after consonants is the vowel `i` (*djy*).

Letter values written from general knowledge, no source opened; checked against the dev part of hat_latn_broad.

Numbers: 0 to 100, 1000 and the powers of ten (di mil 10,000) from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank
copy); 1 is youn as in the Wiktionary translations of the English number words (en in counting); milya 10⁹ as in the FLORES-200 sentences.
200 to 999,999 by multiplication from the same words.

## Score (WikiPron `hat_latn_broad`)

| split | words | broad acc / PER | lang acc / PER | espeak-ng broad | espeak-ng lang |
|---|---|---|---|---|---|
| dev | 1362 | 97.5% / 0.6% | 97.5% / 0.6% | 25.2% / 33.1% | 25.2% / 33.1% |
| test (once, 2026-12-22) | 329 | 97.3% / 0.6% | 97.3% / 0.6% | 26.1% / 31.3% | 26.1% / 31.3% |

No folds beyond notation. The espeak voice writes its own symbols for the nasal vowels and r, so part of its distance is notation.

## Known gaps

* Vowels nasalised by a following m or n in speech (*chamo* `ʃãmo`) are read as written.
* French words left in French spelling are read with Creole letter values.
