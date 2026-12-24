# Eastern Lawa (`lwl`)

Rules in `data/rules/lwl.rules`, Thai letters: the Royal Society's table for Western Lawa with the additions for Eastern Lawa (ฌ ʄ, อฺ ɒ, vowel sequences with a
hyphen). ซ ล อ before the first consonant are presyllables with ə; ฮ + sonorant is voiceless. Stress on the last syllable.

**Score.** WikiPron `lwl_thai_broad` (203 words of the development part, evaluation only): **84.2%** of words as written, 100% with the notation folds of
`tools/collapse_lwl.py` (raised ᵊ ᵐ ⁿ ᵑ). The rules were finished on these words.

Sources: Thai Wikipedia "ภาษาเลอเวือะ" (tables of the Society's manual, sounds after Munn 2017); Wikipedia "Lawa language"; Chan's numerals (Numeralbank copy).

## Known gaps

* There is no official spelling for Eastern Lawa; writers use the Western one.
* Consonants that the list does not have (ฮร, ʼล, ʼย) follow the Western table.
* Creaky voice in two numerals is not marked; no word for zero or a million (the Thai word is read for zero).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **90.0%** of 50 words, 3.2% phone errors (without the folds of `tools/collapse_lwl.py`: 78.0%).
