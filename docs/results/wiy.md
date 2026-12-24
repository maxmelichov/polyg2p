# Wiyot (`wiy`)

Rules in `data/rules/wiy.rules`, for the spelling of Teeter's grammar: `c` t͡s, `č` t͡ʃ, `d` ɾ, `g` ɣ, `b` β, `o` ɑ, h after a stop aspiration, else
inside a word ʔ. The accented vowel is written with a stress mark.

**Score.** `wiy_latn_broad` (WikiPron, evaluation only), development part, 133 words: **93.2%** of the words, 1.1% phone errors with the fold of
`tools/collapse_wiy.py` (the list writes the accent as a tone mark, the rules as stress; without it 0% and 17.1%). Most of the other
differences are entries of the list with o for ɑ.

Source: Wikipedia "Wiyot language", after Teeter 1964.

## Known gaps

* The spelling of the Wiyot Tribe gives the same letters other values (b d g are p t k) and is read wrongly.
* The difference between the two accents is not written. No number words and no letter names. No sample text was at hand.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **94.4%** of 18 words, 1.0% phone errors (without the folds of `tools/collapse_wiy.py`: 0.0%).

Digits are read in English; this is our choice, no source for the language says so.
