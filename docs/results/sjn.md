# Sindarin (`sjn`)

Rule file `data/rules/sjn.rules`, no lexicon. ch `χ`, dh `ð`, th `θ`, final f `v`, lh `ɬ`, rh `r̥`, y `ʏ yː`, short i u `ɪ ʊ`. Stress as in Latin.

Sources: Wikipedia "Sindarin"; numerals from Wiktionary (number list for Sindarin): 0 to 20, the tens, 100 and
1000; it does not say how they join, so other numbers are read digit by digit.

**Score.** Reference: English Wiktionary's transcriptions (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **100.0%** of 1 words, 0.0% phone errors (without the folds of `tools/collapse_sjn.py`: 100.0%); espeak-ng `sjn` 100.0%, 0.0%.
On the other 7 (development part): 100.0%. Ten words are all there is.

espeak-ng `sjn` differs in 7 of 397 Tatoeba words (2026-12-22, after folding length and e/ɛ, o/ɔ); that is
agreement, not accuracy. ll inside a word is written `ll`; some words have `ɬ` by etymology. The thousands are not attested.
