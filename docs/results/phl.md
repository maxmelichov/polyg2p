# Palula (`phl`)

Rules in `data/rules/phl.rules`: the Latin transcription of the grammar and vocabulary of H. Liljegren, and the community alphabet in Arabic script
(ڇ څ ݜ ڙ ݨ). Doubled vowels are long, the acute is written as the stress, the ending `-u` is o, but u after `áa`.
Numbers are vigesimal (`dúbhiše dáaš` 50).

Sources: Wikipedia "Palula language"; numeralbank/channumerals "Phalura" (CC BY 4.0) and the English Wiktionary for the numbers.

**Score.** Development part of the WikiPron list (1771 words, Latin spelling): 93.8% (without the folds of `tools/collapse_phl.py` 5.0%: the list writes
long vowels twice and bʱ as b h).

## Known gaps

* The falling and the rising accent (`áa`, `aá`) are not told apart in the output.
* The Arabic spelling was not measured. A short vowel that is not written is read a; it has no accent. Numbers above 100: no joining word.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **90.8%** of 402 words, 2.5% phone errors (without the folds of `tools/collapse_phl.py`: 4.7%).
