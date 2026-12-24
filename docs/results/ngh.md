# Nǀuu, Nǁng (`ngh`)

Rules in `data/rules/ngh.rules` for the community spelling: five clicks with their releases (g n h q x ʼ), q after a vowel for epiglottalised vowels,
circumflex for nasal ones, x [χ].

**Score.** Not a measurement: part of the letter values was fitted to the same list. WikiPron, Nǀuu, broad, development part, 205 words: 88.3%, 3.0%
phone errors with the folds of `tools/collapse_ngh.py`, 48.8% without (mostly ɑ against ə).

Sources: Wikipedia "Nǁng language"; K. Jones and B. Sands, slides on the Nǀuu, Nama and Afrikaans dictionary (2022).

## Known gaps

* No openable page lists all letters with their values; those the sources leave out were worked out on the development words.
* /a/ is always ɑ: the reference has ə in about half of the words. ǀʼ against nǀʼ (ŋ̥ǀˀ, ŋǀˀ) is not tested by the list.
* Tones are not in the spelling and not written. Digits are read in English (our choice, no source for the language says so): no source for the numbers was found.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **82.8%** of 58 words, 5.5% phone errors (without the folds of `tools/collapse_ngh.py`: 43.1%).
