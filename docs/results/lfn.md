# Lingua Franca Nova (`lfn`)

Rule file `data/rules/lfn.rules`, Latin spelling only (the Cyrillic one is not covered). c `k`, j `ʒ`, x `ʃ`, glides `j w` for i u as the
grammar describes, `ŋ` before c g. Stress on the vowel before the last consonant, plural -s not counted. Numbers to 999,999,999,999.

Sources: Wikipedia "Lingua Franca Nova"; the same article in Lingua Franca Nova (letters, stress, numerals).

**Score.** Reference: English Wiktionary's transcriptions (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **100.0%** of 24 words, 0.0% phone errors; espeak-ng `lfn` 66.7%, 7.9%. Stress on the right vowel in 95.0% of the 20 words
where it is marked (espeak-ng 95.0%). On the other 132 (development part): 97.7%.

As a plausibility check only, espeak-ng `lfn` agrees on all but 2 of the 1465 most frequent words of
the Tatoeba sentences (2026-12-22; r/ɾ, glides, secondary stress folded). That is agreement with another rule set, not accuracy; the
stress of words in -s was corrected after looking at that list.
