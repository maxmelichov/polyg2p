# Gamilaraay (`kld`)

Rules in `data/rules/kld.rules`, the dictionary spelling: `dh nh` dental, `dj ny` palatal, `ng` ŋ, `r` ɻ, `rr` r, doubled vowels long; stops are written voiced. All long
vowels are stressed (the first with the main mark), else the first syllable.

**Score.** Development part of WikiPron `kld_latn_broad` (407 words): 76.2% of the words, 6.0% phone errors; with the folds of `tools/collapse_kld.py` 87.0% and
3.3%. Many of the remaining differences are entries that keep letters of the spelling (banay with y) or read one letter two ways (r, ng, ny).

Sources: Wikipedia "Gamilaraay language"; J. Giacon in E. Chan, "Numeral Systems of the World's Languages".

## Known gaps

* No numbers: recent words exist for 1 to 10, 100 and 1000, but the way they are joined was not found.
* wa said as [wo] and the secondary stress of short vowels are not written. No running text was at hand for a check.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **88.0%** of 108 words, 3.3% phone errors (without the folds of `tools/collapse_kld.py`: 74.1%).

Digits are read in English; this is our choice, no source for the language says so.
