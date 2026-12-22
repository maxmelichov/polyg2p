# Uyghur in Cyrillic (`ug-cyrl`)

`data/rules/ug-cyrl.rules` respells the Cyrillic alphabet used in Kazakhstan in the Arabic one, letter for letter, and `ug` reads the result with
its numbers. 

**Score.** Reference: Wiktionary's transcriptions of the word in the main script (evaluation only). Words with sha256 % 5 = 0 were kept
apart and scored once (2026-12-22): **98.9%** of 545 words, 0.2% phone errors (without the folds of `tools/collapse_ug_cyrl.py`: 97.8%). On
the other 2127 (development part): 98.4%. The Cyrillic spellings were made from the Arabic ones by the letter table.

Checked 2026-12-22 on the 32 words Wiktionary lists as "Cyrillic spelling of" an Arabic-script entry: 31 get the same reading.
Not shown by the Cyrillic spelling: a hamza after a consonant.
