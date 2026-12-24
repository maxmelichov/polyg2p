# Abaza (`abq`)

Rule file `data/rules/abq.rules`. Variety: literary standard (Tapanta), Cyrillic. **Status: indicative**.
The spelling writes every consonant: ejectives `kʼ` (кӏ, къ `qʼ`), labialised `kʷ` (кв), palatal `kʲ` (кь), `ʕ ʕʷ` (гӏ гӏв),
`ħ` (хӏ), `q͡χ` (хъ), laterals `ɬ ɮ` (тл ль). у is `w` next to a vowel.

Not written: stress. The file uses the Abkhaz rule (closed last syllable or -ра, else the last but one), a guess for Abaza.

Sources: Wikipedia "Abaza language" (letter values), checked against the inventory of the Russian article; numerals: Wiktionary
(1 to 20, 100, 1000) and V. Chirikba in E. Chan's survey (Numeralbank copy). From 300 on only 1000 and 2000 are words, the rest is read
digit by digit. 0 is the Russian word. The linking -и in compound hundreds (шви закӏы 101) is
inferred from the twenties (гӏважви закӏы 21) and from Abkhaz; a speaker should check it.

Gold: `wikt_abq` (Wiktionary transcriptions, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng
voice. Stress is free and follows the accent class of the morphemes (P. Arkadiev, lecture 2020: asará 'to cut out', asára 'lambs'); the rule here is only the most
common outcome.

The list is far too small for a score; it only shows that nothing is badly wrong.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 23 | 73.9% | 6.6% | 87.0% | 3.3% |
| **test** | 10 | 30.0% | 16.1% | 30.0% | 16.1% |

The lang score folds гъ `ʁ`~`ɣ` and хъ `qχ`~`q`.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
