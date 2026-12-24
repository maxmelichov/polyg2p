# Romani (`rom`)

Rules in `data/rules/rom.rules`. The standard of the International Romani Union (`ć ś ź ʒ`, `q θ ç`) and the academic spelling (`č š ž dž`), read by the rules
of Vlax Romani with `ly ny` as `ʎ ɲ`; also `ď ť ň ľ` of the Slovak and Czech spelling and `dzh chh` of the Romani Wikipedia. Stress on the last syllable, not on case endings, or on a written accent.

**Score.** Reference: the Romani list of the English Wiktionary (evaluation only), development part, 96 words, many of them letter names: **79.2%**, 12.0%
phone errors; with the folds of `tools/collapse_rom.py` 90.6%, 6.4%.

Sources: Wikipedia "Romani alphabets" and "Romani language"; Y. Matras, "Romani" (ELL); the numbers of `rmy`.

## Known gaps

* Romani has no single standard: `rr`, `čh`, `dž`, `ǎ` differ by dialect and one reading is given.
* No word for zero was found in the sources.
* English-based spelling (`chang`) is not read: `ch` is `x`. The Cyrillic spellings are not covered.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **88.6%** of 35 words, 10.1% phone errors (without the folds of `tools/collapse_rom.py`: 80.0%).

0 is read in Romanian; this is our choice, no source for the language says so.
