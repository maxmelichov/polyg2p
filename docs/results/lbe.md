# Lak (`lbe`)

Rule file `data/rules/lbe.rules`. Variety: the literary standard (Kumukh), Cyrillic. **Status: indicative**.
Consonants: ejectives (кь `qʼ`), strong ones by doubling (ттурлу `tːurlu`; къ `qː` against хъ `q`), labialised velars, uvulars and
postalveolars with в. The pharyngealised vowels (аь оь, я ю after a consonant) are written as they sound, `æ œ`; the
spread of the pharyngealisation to the rest of the word is not written.

Not in the spelling: length of a few vowels, and stress, which the literature calls little studied. The file stresses the last
closed syllable, else the last but one (after Anderson 1997, as quoted by the Russian Wikipedia).

Sources: Wikipedia, English and Russian articles on Lak; E. Chan, Numeral Systems of the World; numerals up to the hundred
thousands and the reading of decimals (щаллусса ва): Digiev's Russian-Lak phrasebook.

Gold: `wikt_lbe` (Wiktionary transcriptions, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng
voice. The list is far too small for a score; it only shows that nothing is badly wrong.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 17 | 70.6% | 9.5% | 88.2% | 4.1% |
| **test** | 4 | 75.0% | 5.3% | 100.0% | 0.0% |

The lang score folds the two ways to write the pharyngealised vowels (`aˤ`~`æ`).
