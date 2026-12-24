# Manx (`glv`)

Rules in `data/rules/glv.rules`: the Bible spelling. Consonants are slender beside a written i, `çh` tʃ, `gh` x or ɣ, a silent final e lengthens the vowel before it. Stress on the first
syllable, on the second when that has a long vowel. Numbers by twenties (`nane as feed`).

**Score.** Reference: the English Wiktionary list (WikiPron `glv_latn_broad, glv_latn_narrow`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **72.1%** of 548
words, 10.1% phone errors with the folds of `tools/collapse_glv.py`; 67.5% and 11.8% without them.

Sources: Wikipedia "Manx language"; Wiktionary number list; G. Broderick in E. Chan, Numeral systems of the world (check of the numbers).

## Known gaps

* The spelling is only partly regular: `aa`, `ea`, `ai` and final slender consonants have one value here.
* No word for a million (read as a thousand thousands).
* Weakening between vowels and pre-occlusion are left out.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **56.6%** of 145 words, 15.8% phone errors (without the folds of `tools/collapse_glv.py`: 52.4%).

**2026-12-23.** *k* is slender before *i y ee eu*, not before other *e* (*keirdey, kennip*; Wikipedia: *keyl* with the broad one). Development 72.1% → 72.4%; the third that was not looked at stays at 74.4%.

**2026-12-23, second round.** In a word of one syllable *-ah* is `aː` (*brah*) and *-y* `ə` (*sy*); both rules stood in the file but never applied. Development 72.4% → 72.8% (without the folds 67.9% → 68.2%).
