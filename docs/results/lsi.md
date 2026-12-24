# Lacid (`lsi`, Lashi)

Rules in `data/rules/lsi.rules`: `b d g z j` plain stops, `x c` tsʰ tʃʰ, `h` after m n ng l r y and `p t k zh jh` creaky vowels, `aid oid ain oin` at ot an on.

**Score.** Word list of the English Wiktionary (WikiPron, many words from two transcribers), development part only: **96.2%** of 80 words, 1.0% phone
errors with the folds of `tools/collapse_lsi.py`; 3.8% without. The folds take away the tones, the creaky voice, ʔ and the voicing of stops, so
these are not tested by this number.

Sources: Kachin orthography portal (ILCAA), Lacid; Hkaw Luk, "A Grammatical Sketch of Lacid" (2017).

## Known gaps

* Tones: only the sign `'` is read; `:` and `"` are taken for punctuation, and words without a sign get no tone.
* No word for zero, a million or %.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **81.2%** of 16 words, 5.9% phone errors (without the folds of `tools/collapse_lsi.py`: 0.0%).

0 is read in Burmese; this is our choice, no source for the language says so.
