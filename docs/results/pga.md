# Juba Arabic (`pga`)

Rules in `data/rules/pga.rules`, for the usual Latin spelling; there is no official one. `f` is ɸ, `j` ɟ, `sh` ɕ, `v` β. A doubled vowel is
stressed, not long; a word without one (or a written accent) has the stress on its first closed syllable before the last one, else on
the first syllable. Numbers: `tinén`, `órbo mía`, `alfén`.

**Score.** `pga_latn_broad` (WikiPron, evaluation only), development part, 94 words: **98.9%** of the words, 0.2% phone errors, no folds. The
list has no stress marks, so the stress is not scored.

Sources: S. Manfredi and S. Petrollino, "Juba Arabic" (Survey of Pidgin and Creole Languages, 2013), stress and numbers; Wikipedia "Juba Arabic", after Watson, "Juba Arabic for Beginners" (SIL 2015).

## Known gaps

* Texts that do not double the vowel (`zaman`, `binia`, `katulu` for the passive) hide a stress on a later syllable. The open vowels ɪ ɛ ɔ ʊ are not written.
* `c q x` of names and loans are read k k ks. h, often silent, is always written. No sample text was at hand.
* 21 to 99 (`wáhid u ishrín`), the `u` after hundreds and thousands and `sífir` follow Sudanese Arabic: the source has no such numbers.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 14 words, 0.0% phone errors.
