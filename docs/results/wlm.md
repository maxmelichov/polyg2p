# Middle Welsh (`wlm`)

Rules in `data/rules/wlm.rules`: manuscript spelling of the 12th to 14th centuries. `u` is ʉ or v, `w` u or w, `d` ð inside a word, `t c p` d ɡ b after a vowel, `y` ə or ɨ in the last
syllable. Stress on the penult. Numbers by twenties, with the mutations.

**Score.** Reference: the English Wiktionary list (WikiPron `wlm_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **81.2%** of 320
words, 4.3% phone errors with the folds of `tools/collapse_wlm.py`; 75.0% and 5.9% without them.

Sources: Wikipedia "Middle Welsh"; Wiktionary "Appendix:Middle Welsh pronunciation".

## Known gaps

* `d` for d after a prefix or after r, and `t` for t at the end, are not told apart from ð and d.
* `u` before a vowel is read v (or ʉ after b).
* No running text was available for the check of letters. No source gives the million: from 1,000,000 on the digits are read.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **84.5%** of 84 words, 4.0% phone errors (without the folds of `tools/collapse_wlm.py`: 64.3%).
