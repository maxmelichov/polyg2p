# Juba Arabic (`pga`)

Rules in `data/rules/pga.rules`, for the usual Latin spelling; there is no official one. `f` is ɸ, `j` ɟ, `sh` ɕ, `v` β. A doubled vowel is
stressed, not long; a word without one (or a written accent) gets no stress mark.

**Score.** `pga_latn_broad` (WikiPron, evaluation only), development part, 94 words: **98.9%** of the words, 0.2% phone errors, no folds. The
list has no stress marks, so the stress is not scored.

Sources: Wikipedia "Juba Arabic", after Watson, "Juba Arabic for Beginners" (SIL 2015).

## Known gaps

* Stress is not written in words spelled without a doubled vowel or an accent: the source states no rule for them. The open vowels ɪ ɛ ɔ ʊ are not written.
* h, often silent, is always written. No number words: only one to five were found, in two spellings. No sample text was at hand.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 14 words, 0.0% phone errors.
