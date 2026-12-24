# Ternate (`tft`)

Rules in `data/rules/tft.rules`: Latin spelling after the Indonesian model. `c j` t͡ʃ d͡ʒ, `ng ny`, `r` ɾ; stress on the last syllable but one, or on a written accent or a doubled last vowel. Native numbers (`nyagimói se rimói`).

**Score.** Development part of the Wiktionary lists (evaluation only), 1035 words: 95.3% of words, 1.0% phone errors; with the folds of `tools/collapse_tft.py` 99.1% and 0.2%. Stress is not scored.

Sources: F. S. Watuseke, "The Ternate language" (1991); Wikipedia "Ternate language".

## Known gaps

* Compounds stressed on the last syllable are not marked in the spelling; the glottal stop before vowels is left out.
* `juta` for a million is the Indonesian loan, not from a source.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **99.6%** of 229 words, 0.1% phone errors (without the folds of `tools/collapse_tft.py`: 98.3%).

0 is read in Indonesian; this is our choice, no source for the language says so.
