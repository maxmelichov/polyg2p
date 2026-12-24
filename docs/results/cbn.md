# Nyah Kur (`cbn`)

Rules in `data/rules/cbn.rules`, Thai letters in the spelling of the Royal Society of Thailand (2016): vowel signs written first are moved behind their consonant or
cluster, ฮ + sonorant is voiceless, ฮึ is a nasal syllable, ่ makes the syllable breathy (`̤`), short open vowels end in ʔ.

**Score.** WikiPron `cbn_thai_broad` (122 words of the development part, evaluation only): **96.7%** of words as written, 100% with the folds of
`tools/collapse_cbn.py` (marks over ŋ ɲ that the evaluation drops). Several of these words are also the examples of the spelling table.

Sources: Thai Wikipedia "ภาษาญัฮกุร" (tables of the Society's manual); English Wikipedia "Nyah Kur language"; Chan's numerals (Numeralbank copy).

## Known gaps

* No word for zero or a million in the source; the Thai word is read for zero.
* No running text was at hand; words written together (without spaces) are not divided.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **96.6%** of 29 words, 1.0% phone errors (without the folds of `tools/collapse_cbn.py`: 96.6%).
