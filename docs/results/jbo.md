# Lojban (`jbo`)

Rule file `data/rules/jbo.rules`, no lexicon. The preferred sounds: c `ʃ`, j `ʒ`, y `ə`, ' `h`, e `ɛ`; stress on the penult, syllables with y not
counted, capital vowels as written stress; one-syllable words without a mark. Numbers digit by digit, ki'o for three zeros.

Sources: Wikipedia "Lojban", "Lojban grammar"; digits from Wiktionary and languagesandnumbers.com.

**Score.** Reference: English Wiktionary's transcriptions (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **99.4%** of 329 words, 0.2% phone errors (without the folds of `tools/collapse_jbo.py`: 67.5%); espeak-ng `jbo` 97.0%, 0.8%.
Stress on the right vowel in 92.0% of the 314 words where it is marked (espeak-ng 96.2%). On the other 1289 (development part): 98.4% (97.4% before). Corrected from it: a word that begins with a vowel gets the glottal stop of its obligatory pause (.a'a
ʔaha). Two thirds of the words with another stress are short words, which are written without a mark here; the others are words with an apostrophe
(balcu'e), which the entries stress on the last syllable but two against the grammar.

As a plausibility check only, espeak-ng `jbo` agrees on all but 5 of the 1385 most frequent words of
the Tatoeba sentences (2026-12-22; e/ɛ, n/ŋ, secondary stress and affricate letters folded).
The pause written with a full stop is output only as the glottal stop before a vowel.
