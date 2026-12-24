# Inuktitut (`iu`)

Rule file `data/rules/iu.rules`. Eastern Canadian Inuktitut in syllabics and in Roman letters; both give the same reading. Notation
is phonemic: i u a, long vowels `ː`, doubled consonants written twice, g [ɣ], r [ʁ] ([ɴ] before nasals), ng [ŋ]. Stress on the last
syllable.
Sources: Wikipedia "Inuit phonology", "Inuktitut syllabics", Unicode character names.
Gold: `wikt_iu`, 14 entries of mixed dialects, too few for a score (`status = indicative`): 11 of the 13 dev entries agree, one of the
two others is a letter name. The test part (one word) was not looked at. espeak-ng has no Inuktitut voice.

**Numbers are read in English**, also those up to ten: the old count goes by twenties and speakers count above ten in English (Dorais, in Chan); this is
our choice, a decision by a speaker is needed. Known gaps: vowel lowering before q and r, consonant assimilation that differs by dialect, h for s in the west.
