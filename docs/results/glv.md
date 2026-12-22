# Manx (`glv`)

Rules in `data/rules/glv.rules`: the Bible spelling. Consonants are slender beside a written i, `çh` tʃ, `gh` x or ɣ, a silent final e lengthens the vowel before it. Stress on the first
syllable, on the second when that has a long vowel. Numbers by twenties (`nane as feed`).

**Score.** Reference: the English Wiktionary list (WikiPron `glv_latn_broad, glv_latn_narrow`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **70.6%** of 548
words, 10.6% phone errors with the folds of `tools/collapse_glv.py`; 66.6% and 12.2% without them.

Sources: Wikipedia "Manx language"; Wiktionary number list; G. Broderick in E. Chan, Numeral systems of the world (check of the numbers).

## Known gaps

* The spelling is only partly regular: `aa`, `ea`, `ai` and final slender consonants have one value here.
* No word for a million (read as a thousand thousands).
* Weakening between vowels and pre-occlusion are left out.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **56.6%** of 145 words, 15.8% phone errors (without the folds of `tools/collapse_glv.py`: 52.4%).
