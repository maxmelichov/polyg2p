# Cha'palaa (`cbi`)

Rule file `data/rules/cbi.rules`; the sources are named at its top.

**Score.** Reference: the word lists of Johansson et al. 2020 ([lexibank](https://github.com/lexibank/johanssonsoundsymbolic), CC BY 4.0),
dictionary words transcribed by the authors. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **93.6%** of 47 words,
1.4% phone errors (without the folds of `tools/collapse_cbi.py`: 2.1%). On the other 214 (development part): 97.7%. The dictionary's
phonetic letters were put into the spelling in use by the table RESPELL of `tools/cldf_gold.py`, so this tests the rules, not the spelling.

Numbers follow the two lists of Chan's "Numeral Systems of the World's Languages" ("Chachi"); 300 to 900 are built like 200, thousands use Spanish mil. 500, 5000 and five million are read with the full word `manda` (*manda patsaʼ*): no source has them, and the short `man` of 50 also means one (*mambatsaʼ* 100). Stress is not marked.
