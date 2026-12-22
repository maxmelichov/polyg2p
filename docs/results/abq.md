# Abaza (`abq`)

Rule file `data/rules/abq.rules`. Variety: literary standard (Tapanta), Cyrillic. **Status: indicative**.
The spelling writes every consonant: ejectives `kʼ` (кӏ, къ `qʼ`), labialised `kʷ` (кв), palatal `kʲ` (кь), `ʕ ʕʷ` (гӏ гӏв),
`ħ` (хӏ), `q͡χ` (хъ), laterals `ɬ ɮ` (тл ль). у is `w` next to a vowel.

Not written: stress. The file uses the Abkhaz rule (closed last syllable or -ра, else the last but one), a guess for Abaza.

Sources: Wikipedia "Abaza language" (letter values), checked against the inventory of the Russian article; numerals: Omniglot (after the
Russian-Abaza dictionary of 1956) and V. Chirikba in E. Chan's survey. The linking -и in compound hundreds (шви закӏы 101) is
inferred from the twenties (гӏважви закӏы 21) and from Abkhaz; a speaker should check it.

Gold: `wikt_abq` (Wiktionary transcriptions, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng
voice. The list is far too small for a score; it only shows that nothing is badly wrong.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 23 | 73.9% | 6.6% | 87.0% | 3.3% |
| **test** | 10 | 30.0% | 16.1% | 30.0% | 16.1% |

The lang score folds гъ `ʁ`~`ɣ` and хъ `qχ`~`q`.
