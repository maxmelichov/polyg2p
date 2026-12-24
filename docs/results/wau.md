# Wauja (`wau`)

Rules in `data/rules/wau.rules`, for the spelling of the village school: `x` t͡ʃ, `j` ʐ, `o` ɨ, `g` ɢ, `n` before a consonant or at the end a nasal
vowel. Stress on a written accent, a final diphthong, else the last syllable but one.

**Score.** `wau_latn_broad` (WikiPron, evaluation only), development part, 118 words: **94.1%** of the words, 0.9% phone errors with the folds of
`tools/collapse_wau.py` (sounds that the descriptions write differently, such as x and g); without them 78.0% and 3.4%. The list has no
stress marks.

Sources: A. V. Postigo's thesis (UNESP 2014); Wikipedia "Wauja language".

## Known gaps

* Many words of two syllables are stressed on the last one, which only a written accent shows.
* Number words are read up to ten; above that Portuguese, which is our choice (words up to twenty are known, but rarely used). No letter names. No sample text was at hand.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **89.3%** of 28 words, 1.8% phone errors (without the folds of `tools/collapse_wau.py`: 75.0%).
