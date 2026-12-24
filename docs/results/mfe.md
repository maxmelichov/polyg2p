# Mauritian Creole (`mfe`)

Status: indicative. Rule file `data/rules/mfe.rules`: the *Lortograf Kreol Morisien* (2011). `ɑ̃ ɛ̃ ɔ̃` for an, en/in, on before a consonant or at the
end, `ʁ` before a vowel (many speakers: ɰ), elsewhere r lengthens the vowel (*zordi* `zoːdˈi`), final stress.

Letter values written from general knowledge, no description opened; checked against the dev part of mfe_latn_broad and
mfe_latn_narrow. Number words: Wikipedia "Mauritian Creole".

## Score (WikiPron `mfe_latn_broad` + `narrow`; espeak-ng has no voice for it)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 248 | 57.3% / 10.4% | 86.3% / 4.1% |
| test (once, 2026-12-22) | 58 | 62.1% / 10.6% | 82.8% / 6.0% |

`tools/collapse_mfe.py` folds the notation of r, of long a and of the glides.

## Known gaps

* Bhojpuri, Hindi and English words keep their own sounds in speech (*rani, parsadi, nonsense*); here they are read as Creole.

## 2026-12-23

* t and d before i and j are the affricates `t͡ɕ d͡ʑ` (*tifi, zordi, dimans*): English Wikipedia, "Mauritian Creole". Of the 11 development words looked at that have ti or di, 6 are written with an affricate only, 4 with a stop only, 1 both ways.
* Fold: this affricate is written tɕ, tʃ or ts.
* Development words, two thirds looked at: lang 85.4 -> 86.6%; the third kept apart: 84.5 -> 85.7%. Without any fold the score falls (58.5 -> 57.3%), because the affricate is written in three ways.
* What the fold gives: the new rule with the old fold is 83.9% (below the 85.1% of the old rule), with the new pairs 86.3% (6 words). Which of the three affricates it is, is not scored; an affricate against a stop is.
