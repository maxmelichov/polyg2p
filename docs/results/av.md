# Avar (`av`)

Rule file `data/rules/av.rules`. Variety: the literary standard, Cyrillic. **Status: indicative**.
The spelling writes all consonants: ejectives, uvulars (къ `qʼ`, хъ `qχ`), laterals (лъ `ɬ`, лӏ `tɬ`, кь `tɬʼ`), pharyngeals
(хӏ `ħ`, гӏ `ʕ`), strong consonants by doubling (кӏкӏ `kʼː`) and labialisation by в (кв `kʷ`).

Not written: stress. It is distinctive (ра́гӏи word, рагӏи́ fodder) and moves within the paradigm. The file stresses the second
syllable: 75 of 116 stress-marked words in the Avar Wikipedia have it there, 24 on the first. About one word in three is
therefore stressed wrongly; a dictionary with stress marks would be needed.

Sources: Wikipedia "Avar language"; E. Chan, Numeral Systems of the World (inventory check); numerals: Wiktionary (number list for Avar), Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0). The decimal
word is the Russian запятая.

Gold: `wikt_av` (Wiktionary transcriptions, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng
voice. The list is far too small for a score; it only shows that nothing is badly wrong.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 74 | 45.9% | 17.1% | 81.1% | 5.0% |
| **test** | 16 | 50.0% | 10.3% | 81.2% | 3.1% |

The lang score folds the length of the stressed vowel, the length of `qχ tɬ` (they have no short partner) and `qʼ`~`qχʼ`. In the 14
dev words that mark stress the rule is right 10 times.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
