# Jamaican Creole (`jam`)

Rules in `data/rules/jam.rules`, the Cassidy-JLU spelling: `ii aa uu` long, `ie` ɪ̯ɛ, `uo` ʊ̯o, `-hn` nasal vowel, `ch j sh` tʃ dʒ ʃ, syllabic l m n. Doubled letters, `ck`, `ph` and a few other letters of English-like spellings are read too.

**Score.** Scored on the development part (words with sha256 % 5 != 0) of WikiPron `jam_latn_broad` (English Wiktionary, CC BY-SA, evaluation only). 307 words: **73.0%** with the folds of `tools/collapse_jam.py`, 10.1% phone errors; 47.9% without. Most errors are words in English spelling (bruck, peas, politrickster).

**Stress.** The first heavy syllable (long vowel, diphthong or closed), else the last but one: S. Gooden, *The Phonology and Phonetics of Jamaican
Creole Reduplication* (Ohio State University, 2003), chapter 5.2. The word list has no stress, so this part is not scored.

Sources: "Spelling Jamaican the Jamaican way" (Jamaican Language Unit, 2001); Wikipedia "Cassidy/JLU orthography", "Jamaican Patois"; APiCS Online, "Jamaican" (Farquharson); numbers: English Wiktionary, Wikivoyage phrasebook.

## Known gaps

* Words in English spelling are read letter by letter.
* Words whose stress the lexicon decides (*uman*, *wikid*, *mada* 'religious leader'; 5 to 8 % of Gooden's list) get the regular one; no
  secondary stress is written. *o* before *r* has spread lips (Jamaican Language Unit); it is written o.
* `paint` for the decimal point and `an` in 101 are spelled from English, no source.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **70.7%** of 75 words, 12.3% phone errors (without the folds of `tools/collapse_jam.py`: 44.0%).

## 2026-12-23

* English spellings are told by letter groups that Cassidy-JLU does not have: final *-er* is a (*higgler*), *-ie* after a syllable ɪ (*yardie*), *-kle -ggle* a syllabic l, *ea* iː, *qu* kw; before *ck, tch* and doubled consonants u is ʌ (*bruck*) and o is a (*shotta*). Regularities of the development words, no source.
* Two thirds looked at: 70.8 -> 74.1%; the third kept apart: 68.4 -> 70.5%. A Jamaican text in the Cassidy spelling (1 500 words) changes in one word.
