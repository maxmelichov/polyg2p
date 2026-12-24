# Brunei Malay (`kxd`)

Rules in `data/rules/kxd.rules`: Malay letter values, `e` ə, last `b d` p t, `ai au oi` at the end aj aw oj, `sy` ʃ.

**Score.** Reference: the Wiktionary list of WikiPron, `kxd_latn_broad`, development part only (262 words): **95.0%** of words, 1.4% phone errors; 96.9% and 1.0% with the
folds of `tools/collapse_kxd.py` (ɲ or n before tʃ dʒ, ɐ or a). The held-out part was not scored.

Sources: Wikipedia "Brunei Malay"; Malay Wikipedia "Bahasa Melayu Brunei".

## Known gaps

* A glottal stop after a last vowel (`buku` said buku'), which the Malay page describes for Brunei and Sarawak, is not written: the word list has none.
* No numbers: no source at hand lists the Brunei forms (the Malay page gives only the sound changes, `besar` basar, `boleh` bulih). Digits are read in Malay (our choice, no source for the language says so). Stress is not written: no description was found.
* e in loans (`ekon`) is read ə; English words in the list are read by the Malay letters. The spelling does not separate au in two syllables (`bau`).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **94.6%** of 56 words, 1.0% phone errors (without the folds of `tools/collapse_kxd.py`: 92.9%).
