# Louisiana Creole (`lou`)

Status: indicative. Rules in `data/rules/lou.rules`: the recent popular spelling (é è ê, sh, dj, æ, œ). `an en` are `ɑ̃`, `in` `ɛ̃`, `on` `ɔ̃`, `un` `œ̃` before a
consonant or at the end; e without an accent is `ə`, r the tap `ɾ`; final stress.

Sources: Wikipedia "Louisiana Creole" (letter table with IPA, numbers); APiCS Online, survey 53; louisianacreoledictionary.com (compound numbers).

**Score.** WikiPron `lou_latn_broad`, development part (210 words, 2026-12-22): 98.1%, 0.6% phone errors; without the fold of `tools/collapse_lou.py` (r
written `r` or `ɾ`) 96.2%, 1.1%. The rules for a vowel before nn (famm, onn, ònn) were chosen with this list in view.

## Known gaps

* There is no single standard; French-style spellings (c, qu, oi, -er) are read only roughly.
* No description of the stress was found. Vowels before m n are more nasal in speech than the spelling shows. No words for `%` and the decimal point.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **92.3%** of 52 words, 3.1% phone errors (without the folds of `tools/collapse_lou.py`: 90.4%).
