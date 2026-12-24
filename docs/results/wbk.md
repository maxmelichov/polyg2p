# Waigali (`wbk`)

Rules in `data/rules/wbk.rules`: the Latin transcription of Degener's grammar, which its Wiktionary entries use: dot below retroflex, macron long, tilde nasal, č š ć ř ň.
Numbers by twenties (`dü wiše doši` 50, `ponč wiši` 100).

Sources: Wikipedia "Nuristani Kalasha language"; numeralbank/channumerals "Waigali" (A. Degener; CC BY 4.0).

**Score.** WikiPron, development part: **99.2%** of 122 words with the folds of `tools/collapse_wbk.py`, 95.1% without. The values of ć c̣ ř ň ë were taken from the same words, so
for those letters it is no independent test.

## Known gaps

* The transcription is a scholar's, not an everyday spelling. The Arabic script is not read.
* 400 to 999 (`wiši wiši` and a rest) and the rest after 1000 are formed by the pattern of the smaller numbers, not from a source. Stress is not described: none.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **90.6%** of 32 words, 2.0% phone errors (without the folds of `tools/collapse_wbk.py`: 87.5%).

0 is read in Pashto; this is our choice, no source for the language says so.
