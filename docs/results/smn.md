# Inari Sámi (`smn`)

Rule file `data/rules/smn.rules`. Variety: official spelling of 1996, modern reading: á and ä are both [æ], â [ə], b d g voiced,
z [dz], ž [dʒ]. Stress on the first syllable; secondary stress on the last syllable but one of a word with an odd number of
syllables, otherwise on the third.
Sources: Wikipedia "Inari Sámi language" (letter values, prosody), Wiktionary number list, Chan, Numeral Systems.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **99.5%** of 217 words, 0.1% phone errors (without the folds of `tools/collapse_smn.py`:
61.8%). On the other 836 (development part): 99.2%.

Known gaps: half-long vowels and consonants and the short/long diphthongs are not in the spelling and not written; compounds are
not split; three-syllable words that end in a consonant get no secondary stress.
