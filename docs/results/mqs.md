# West Makian (`mqs`)

Rules in `data/rules/mqs.rules`: the spelling of Voorhoeve. `t d n l s` dental, `f` ɸ, `c j` t͡ʃ d͡ʒ, `ng ny`, like vowels long; stress on the last syllable but one. Native numbers (`awedéng lo minyé`).

**Score.** Development part of the Wiktionary list (evaluation only), 648 words: 97.4% of words, 0.9% phone errors; with the fold of `tools/collapse_mqs.py` 98.6% and 0.4%. Stress is not scored.

Sources: C. L. Voorhoeve, "The West Makian language" (1982); Wikipedia "West Makian language"; Lukmana and Taha, IJTMER 5/3, 2022 (hundreds, thousands).

## Known gaps

* ə of Indonesian loans is written `e` and read e; words with the stress elsewhere need an accent.
* Thousands above 9000 carry on the pattern of the sources.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **97.9%** of 142 words, 0.7% phone errors (without the folds of `tools/collapse_mqs.py`: 97.2%).

0 is read in Indonesian; this is our choice, no source for the language says so.
