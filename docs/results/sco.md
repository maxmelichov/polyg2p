# Scots (`sco`)

Rules in `data/rules/sco.rules` for the literary spelling, old and new kind (`guid`, `hoose`, `nicht`, `-ie`). Central values where dialects differ (`guid` ɡɪd,
`puir` peːr, `law` lɔː), length after the Scottish Vowel Length Rule, silent d t in `-nd -ld -ct`. Numbers as in `fower hunder an fowerty fower`. Stress: the
root, mostly the first syllable, not on `a- be- de- re- pre- pro- for- the-`, before `-tion`.

**Score.** Reference: Wiktionary (WikiPron `sco_latn_broad`, evaluation only), development part, 673 words: **67.0%** of the words, 10.2% phone errors with the
folds of `tools/collapse_sco.py` (dialect values of a, aw, ui; length; ç / x); 46.7% and 17.6% without them. The rules were written looking at this part.

Sources: Wikipedia "Modern Scots", "Phonological history of Scots"; scots-online.org "Numbers", "Pronunciation" (word stress); C. Young, "Scots Learners' Grammar".

## Known gaps

* No standard spelling; `ea ei ai` before some consonants, s / z and θ / ð inside words are guesses. Romance words can have the wrong stress.
* Words with English spelling are read by the Scots rules. Hyphenated words are read as one word. No word for %.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **60.4%** of 192 words, 13.8% phone errors (without the folds of `tools/collapse_sco.py`: 36.5%).
