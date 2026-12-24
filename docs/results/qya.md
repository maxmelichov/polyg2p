# Quenya (`qya`)

Rule file `data/rules/qya.rules`, no lexicon. Late Noldorin Quenya: `ɛ ɔ` short and `eː oː` long, ty `c`, hy `ç`, hw `ʍ`, hl hr `ɬ r̥`, ht `çt xt`.
Stress as in Latin.

Sources: Wikipedia "Quenya" (after Appendix E and Tolkien's Outline of Phonology); numerals from Wiktionary (number list for
Quenya): 0 to 20, the tens, 100, 1000 and up; it does not say how they join, so other numbers are read digit by digit.

**Score.** Reference: English Wiktionary's transcriptions (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **99.0%** of 419 words, 0.3% phone errors (without the folds of `tools/collapse_qya.py`: 61.1%); espeak-ng `qya` 91.6%, 3.0%.
Stress on the right vowel in 97.8% of the 409 words where it is marked (espeak-ng 97.8%). On the other 1554 (development part): 98.9% (94.2% before). Corrected from it and from the paragraph on clusters in Wikipedia: ny, ly, ry are the palatal [ɲ ʎ rʲ], and
ht after e and i is [çt], which the order of two rules had made [xt]. The reference writes the older [x] for h before a vowel; that is
folded.

As a plausibility check only, espeak-ng `qya` differs in 31 of 544 Tatoeba words (2026-12-22), most of them
notation (`tj`/`c`, `tt`/`tː`). The numerals above 12 are partly reconstructions by the community.
