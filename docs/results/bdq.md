# Bahnar (`bdq`)

Rules in `data/rules/bdq.rules`, the spelling of the SIL dictionary: a breve is a short vowel or, at the end of a word, ʔ; other vowels are long except before h
and in presyllables; `i u o` beside a vowel are j and w; a word that begins with a vowel has ʔ. Stress on the last syllable.

**Score.** WikiPron `bdq_latn_broad` (172 words of the development part, evaluation only): **98.8%** of words as written, 100% with the one fold of
`tools/collapse_bdq.py` (ʰ or h after a stop). The rules were finished on these words, so expect a little less on new ones.

Sources: Banker, Banker and Mo, "Bahnar Dictionary" (SIL 1979), phonology and orthography chapters; Wikipedia "Bahnar language"; Chan's numerals (Numeralbank copy).

## Known gaps

* No word for zero or a million in the source: 1,000,000 is read as a thousand thousands.
* Older books write some short vowels without the breve; they come out long.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **84.6%** of 26 words, 4.0% phone errors (without the folds of `tools/collapse_bdq.py`: 84.6%).

0 is read in Vietnamese; this is our choice, no source for the language says so.
