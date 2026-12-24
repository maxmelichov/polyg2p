# Tabasaran (`tab`)

Rule file `data/rules/tab.rules`. Variety: the literary standard (southern dialect), Cyrillic. Strong consonants by doubling, къ `qː`, кь
`qʼ`, гъ `ʁ`, гг `ɣ`; жв чв шв are the labialised postalveolars; я ю after a consonant `æ y`.

**Score.** Reference: the Tabasaran words of the Database of Semantic Shifts (github.com/lexibank/datsemshift, CC BY 4.0) with the spelling
of Wiktionary (evaluation only) and of Daghestanian Loans (CC BY 4.0), joined by meaning (`tools/concept_gold.py`), so some pairs are
different words or forms. Only 13 words, too few to keep some apart: all were seen while the rules were checked. 11 of the 13 are read as
the reference has them after the folds of `tools/collapse_tab.py`.

Not written: aspiration, the affricates `dʒ dz` (spelled like ж з), stress. Stress is put on the second syllable: that is its place in verbs, in
nouns it moves, and the joining `-на` of numbers (`къанна`, `варжна`) gets it too, which no source says (minlang.iling-ran.ru "Табасаранский язык").

Sources: Wikipedia "Tabasaran language", the Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0), Russian "Табасаранская письменность"; numerals: the same series, E. Chan's
survey, Wiktionary (number list for Tabasaran). No word for a million was found: from 1,000,000 on the digits are read.
