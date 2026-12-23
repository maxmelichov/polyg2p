# Gawri (`gwc`)

Rules in `data/rules/gwc.rules`: the alphabet of the Gawri community (Urdu letters with ڄ څ ݭ ݪ), its vowel signs and its five tone marks, which come out as
tone letters. Text without the signs is read with a for a missing short vowel, iː for ی, oː for و, and without tone.
Numbers are the vigesimal ones (`ɬaː teː biʃ` 23, `daːʃ teː dubiʃ` 50).

Sources: Wikipedia "Gawri language"; numeralbank/channumerals "Kalami (Bashkarik)" (CC BY 4.0) for the numbers.

**Score.** Development part of the WikiPron list (130 words, nearly all proper names without vowel signs): 53.1% with the folds of
`tools/collapse_gwc.py` (tones taken off, ə = a), 1.5% without them.

## Known gaps

* No openly licensed text with the vowel signs was found (searched 2026-12-23): the Gawri magazine corpus is CC BY-NC, Baart's word list and texts have no licence.
* Usual text has neither vowel signs nor tone marks: its short vowels are a default and no tone comes out, and iː i eː e or oː o uː u are not told apart. The tone marks were never run on real text: none with full signs was at hand.
* The rest after 100 and 1000 stands without a joining word: no source for one. No words for %, & and the decimal point.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **57.1%** of 35 words, 13.0% phone errors (without the folds of `tools/collapse_gwc.py`: 5.7%).
