# Mon (`mnw`)

Rules in `data/rules/mnw.rules`: the first consonant decides the register, clear or breathy (`̤`), and the register the value of every vowel sign; bare consonants before another are presyllables with ə; stacked consonants, subscripts and finals are read.

**Score.** WikiPron `mnw_mymr_broad` (668 words of the development part, evaluation only): **39.8%** of words, 30.4% phone errors as written; 59.7% and 20.1% with `tools/collapse_mnw.py`. The list mixes transcribers and dialects and has two or more forms for many words. Running text is not measured and is probably worse than the list: frequent words have irregular readings. Those that Jenny gives (not, get, exist, finish, one, the particles ra and rong) are read by themselves; others may still be wrong.

Sources: M. Jenny, "The Verb System of Mon" (2005), chapters 1.5, 2, 5, 6.3; Wikipedia "Mon alphabet", "Mon language"; Chan's numerals (Numeralbank copy, M. Jenny).

## Known gaps

* The spelling is historical: ံ is m or ʔ, ု ူ ဳ have more than one value, some final letters are silent. The rules take the commonest.
* Pali words with unwritten vowels are often wrong.
* Words written without a space are read as one, so a bare consonant before the next word becomes a presyllable; from a million on the digits are read.
* The vowel of ကေုာံ "and" (read kom) is in no source at hand. The special form of 5 in 15 and 25 (ʔiʔsɔn in Chan) is not produced.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **54.6%** of 152 words, 22.6% phone errors (without the folds of `tools/collapse_mnw.py`: 32.9%).
