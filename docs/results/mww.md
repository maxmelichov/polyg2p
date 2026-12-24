# White Hmong (`mww`)

Rules in `data/rules/mww.rules`: the Romanized Popular Alphabet. A syllable is a consonant, a vowel and a tone letter (b j v s g m d) that has
no sound of its own; a letter counts as the tone when it follows a vowel and no vowel follows. Prenasalized stops are nasal + stop (`np` mb).

**Score.** Reference: WikiPron `mww_latn_broad` (evaluation only), development part, 383 words: 77.8% broad, **99.0%** with the folds of
`tools/collapse_mww.py` (ɒ and ɔ for the letter o, raised letters for l and ɴ); phone errors 0.7%. That x and tx are ɕ, t͡ɕ before i was read off this list.

Sources: Wikipedia "Hmong language", "Romanized Popular Alphabet"; numbers: the table of the first page and M. Ratliff in Chan's "Numeral Systems of the World's Languages", "Hmong Dleub".

## Known gaps

* `pua` for `puas` from 600 on follows the pattern of `caug` and `caum`; no open source states where it changes.
* Tone sandhi: the changed tone is written (`ib tug dev`, from `tus`; Wikipedia "Tone sandhi"), so the letters are read as they stand; the three words of the development part where a j, v, s or
  m follows b or j keep their tone in the word list too. Whether speakers change more than they write was not found; the low rising d is read where it is written only.
* No sample text was at hand, so coverage was seen on the word list and on hand-typed words only. Pahawh and Nyiakeng Puachue Hmong script are not read.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **99.1%** of 106 words, 0.2% phone errors (without the folds of `tools/collapse_mww.py`: 74.5%).
