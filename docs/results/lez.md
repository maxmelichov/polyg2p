# Lezgian (`lez`)

Rule file `data/rules/lez.rules`. Variety: the literary standard, Cyrillic. **Status: indicative**.
Consonants with ejectives (кь `qʼ`), labialised ones written with в (кӏвач `kʷʼaʧ`), къ `q` against хъ `qʰ`; vowels уь `y`,
я after a consonant `æ`. Stress is regular: the second syllable of the word (Haspelmath 1993).

Not written: aspiration, which is distinctive (`p`~`pʰ`, `t`~`tʰ`, `k`~`kʰ`, `ts`~`tsʰ`, `tʃ`~`tʃʰ`); the file writes the
plain consonant. The doubled letters of texts before 1962 (`ччил`) are read as one plain consonant, `ы` ə. Fast-speech vowel loss and nasal vowels are left out. Russian loans and names get the native stress.

Sources: Russian Wikipedia "Лезгинский язык"; minlang.iling-ran.ru "Лезгинский" (stress); Wikipedia "Lezgian language" (after Haspelmath 1993, Chitoran & Babaliyeva 2007); E. Chan, Numeral Systems of the World;
numerals (base 20): Wikipedia "Lezgian language", E. Chan's survey, and the Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0) (zero).

Gold: `wikt_lez` (Wiktionary transcriptions, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng
voice. The list is far too small for a score; it only shows that nothing is badly wrong.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 3 | 66.7% | 18.2% | 66.7% | 18.2% |
| **test** | 1 | 0.0% | 50.0% | 0.0% | 50.0% |

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
