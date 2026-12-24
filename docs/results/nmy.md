# Namuyi (`nmy`)

Rules in `data/rules/nmy.rules` for the transcription of Pavlík (2017) in the form of the English Wiktionary; there is no spelling in public use.

**Score.** Word list of the English Wiktionary (WikiPron), development part only, no test score taken here: **82.0%** of 283 words, 4.7% phone errors
(without the folds of `tools/collapse_nmy.py`: 66.8%).

Sources: Š. Pavlík, "The Description of Namuzi Language" (Charles University 2017); Wiktionary "About Namuyi"; Wikipedia "Namuyi language".

## Known gaps

* Vowels beside m n ny are nasal in part of the words (`mā` mã), which is not written; `dzhu bbu` are u, the list has also ɯ.
* The tone of a word changes in compounds (nyĭ 2, xruònyî 12): numbers keep the tone of the single word. No word for zero or %.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **83.1%** of 71 words, 4.2% phone errors (without the folds of `tools/collapse_nmy.py`: 71.8%).

0 is read in Mandarin; this is our choice, no source for the language says so.
