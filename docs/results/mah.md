# Marshallese (`mah`)

Rules in `data/rules/mah.rules`: the new spelling (ļ m̧ ņ n̄ o̧, also ḷ ṃ ṇ ñ ọ) and the mission spelling. Surface sounds, not the four abstract vowels:
`b` pˠ, `p` pʲ, `j` tʲ, `d` rʲ, stops voiced between voiced sounds, k r ļ n̄ round next to a short o, u, o̧.

**Score.** WikiPron `mah_latn_narrow`, development part (747 words): 84.5%, 4.4% phone errors with `tools/collapse_mah.py`, 42.7% and 16.4% without. The
folds are vowel length and the two mid heights, which the spelling does not show.

Sources: Wikipedia "Marshallese language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy).

## Known gaps

* Vowels that are long but written once are read short. No stress mark. The short vowels between consonants are not written.
* The mission spelling does not separate l ļ, n ņ n̄, m m̧; those words get the light consonant.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **78.4%** of 190 words, 5.6% phone errors (without the folds of `tools/collapse_mah.py`: 40.0%).
