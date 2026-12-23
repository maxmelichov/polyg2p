# Jèrriais, Norman of Jersey (`nrf`)

Status: indicative. Rules in `data/rules/nrf.rules`: the spelling of the Office du Jèrriais. `th` is `ð`, `tch` `tʃ`, `dg` `dʒ`, a circumflex a long vowel, `C'C` a long
consonant, l before i or y and a vowel silent, ou before a vowel `w`; most final consonants are silent; final stress.

Sources: Wikipedia "Jèrriais" and (fr) "Jersiais"; Office du Jèrriais, numbers 1 to 10; numbersdata.com, 11 to 90.

**Score.** WikiPron `nrf_latn_broad`, development part (119 words, 2026-12-22): 47.1%, 18.8% phone errors; without the folds of `tools/collapse_nrf.py` (r, a)
37.8%, 22.5%. The list mixes the Norman of Jersey, Guernsey and the mainland, often with several forms of one word, so it measures Jèrriais poorly.

## Known gaps

* Guernésiais and mainland Norman spellings (keval, kien, -el) are not modelled. Sounded h is not told from silent h in the spelling.
* `en` is read `ɑ̃` against the vowel table of Wikipedia, which gives `ɛ̃` without a source. au and stress have no source either.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **25.0%** of 24 words, 25.5% phone errors (without the folds of `tools/collapse_nrf.py`: 25.0%).

## 2026-12-23

* *l'y*, final *-on* `ũ`, *x* `ks`, and the number forms (*souaixante, dgiêx-sé, siêx chents, dgiêx mille*). Sources: Société Jersiaise, "Prononciation" (in Jèrriais);
  Office du Jèrriais, page on the numbers (jerriais.org.je/?p=3704).
