# Tai Dam (`blt`)

Rule file `data/rules/blt.rules`, Tai Viet script: vowel signs before the consonant are put in place, ꪮ is a consonant or the vowel ɔ, and the class of the first
consonant with the tone mark (either set) gives the six tones. Final k is ʔ.

Sources: Wikipedia "Tai Viet script", "Tai Dam language"; Wiktionary for the pitch of the tones (after Gedney's description). Numbers to the millions: Vietnamese
Wiktionary and lesson 15 of the course of lichsuvanhoathai.com (in Vietnamese, copy of 2024 in the Internet Archive).

**Score.** Development part of the Wiktionary list, 206 words, tones included: 98.5% of words, 1.1% phone errors (96.1% and 1.7% without the fold of
`tools/collapse_blt.py`). That list is made by a rule program of Wiktionary from the same spelling, so the score says that the rules agree with it, not more. On a running text of
304 words every letter has a rule.

## Known gaps

* No word for zero was found. The 1 of 11, 21 (`ꪹꪮꪸꪒ` et) is inferred from the other Tai languages. A consonant letter alone as a short first syllable (ba-) is joined to the next one. The sign for a repeated word (ꫝ) is not read.
* Wikipedia gives əw for ꪻ, Wiktionary aɰ, which is used here. Tai Dón spelling differs in a few vowels and is not covered.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 44 words, 0.0% phone errors (without the folds of `tools/collapse_blt.py`: 100.0%).

0 is read in Vietnamese; this is our choice, no source for the language says so.
