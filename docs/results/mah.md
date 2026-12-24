# Marshallese (`mah`)

Rules in `data/rules/mah.rules`: the new spelling (ļ m̧ ņ n̄ o̧, also ḷ ṃ ṇ ñ ọ) and the mission spelling. Surface sounds, not the four abstract vowels:
`b` pˠ, `p` pʲ, `j` tʲ, `d` rʲ, stops voiced between voiced sounds, k r ļ n̄ round next to a short o, u, o̧.

**Score.** WikiPron `mah_latn_narrow`, development part (747 words): 89.6%, 3.1% phone errors with `tools/collapse_mah.py`, 43.6% and 15.6% without. The
folds are vowel length and the two mid heights, which the spelling does not show, and one notation of the glide at the start of a word (`eo̧r`).

Sources: Wikipedia "Marshallese language"; number words after B. W. Bender in E. Chan, "Numeral Systems of the World's Languages"; zero, 300 to 900 and % after the Marshallese-English Dictionary (ling.lll.hawaii.edu/dicts/MOD).

## Known gaps

* That dictionary gives a phonemic form for every headword, which decides vowel length and the two mid heights; it is not openly licensed.
* Vowels that are long but written once are read short. No stress mark. The short vowels between consonants are not written.
* The mission spelling does not separate l ļ, n ņ n̄, m m̧; those words get the light consonant.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **78.4%** of 190 words, 5.6% phone errors (without the folds of `tools/collapse_mah.py`: 40.0%).

**2026-12-23.** Development figures in two parts: the errors were read in the first two thirds only (read / not read), but both parts were scored while the rules were tuned, so neither is an unseen figure. Rules: 85.2% / 83.0% to 90.1% / 85.8%; with the fold of the first glide ([ɛ̯] in the list, `j` here) 91.1% / 86.6%.
The vowel of the ending -in takes the colour of the vowel before it (`jojoin` [tʲozʲounʲ]; Wikipedia: "their vowels become diphthongs with second member dependent on the preceding/following
consonant"), w between u and a (`Kuajleen`), `ea` before a final consonant [eɑ], `otem` [wʌdˠʌmʲ] and `Ujlan̄` [wɯzʲlʲɑŋ] as on that page, `iakwe` as `io̧kwe`, k before a final o after a, i without
rounding, `kk` as two sounds like the other double letters. Left: single names, and r, k, ļ that are round or not without a sign.
