# Klingon (`tlh`)

Rule file `data/rules/tlh.rules`, no lexicon. Okrand's Latin transcription with its distinctive capitals: `pʰ tʰ qʰ q͡χ t͡ɬ ɖ ʂ x ɣ ʔ`.
Numbers to 999,999,999.

Sources: Wikipedia "Klingon language", "Klingon grammar"; numerals from Wiktionary.

**Score.** Reference: English Wiktionary's transcriptions (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **97.6%** of 378 words, 0.6% phone errors (without the folds of `tools/collapse_tlh.py`: 97.4%); espeak-ng `piqd` 7.7%, 55.1%.
Stress on the right vowel in 86.3% of the 51 words where it is marked (espeak-ng 45.1%). On the other 1557 (development part): 97.6%. The espeak-ng voice reads the capitals as other letters. The words with another stress have a syllable that ends in '
before the last one ('o'megh): it takes the stress here, as Okrand's rule says, and does not in the entries.

The segments follow a letter table; the stress is an
approximation: a syllable that ends in ' gets it, otherwise the syllable before the common suffixes. Verb prefixes, rare suffixes and
the second stress of some verbs are not analysed. Text that ignores the capitals is misread.
