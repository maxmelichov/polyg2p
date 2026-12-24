# Veps (`vep`)

Rule file `data/rules/vep.rules`. Variety: the literary language. Consonants are soft before front vowels and before ʹ, voiced
consonants stay voiced, ü ö ä are front vowels everywhere. ’ and ' next to a letter are read as ʹ. Stress on the first syllable, secondary on later odd ones.
Sources: Wikipedia "Veps language" (letter values), Wiktionary number list; Chan, Numeral Systems.

**Score.** Reference: [NorthEuraLex](https://github.com/lexibank/northeuralex) (Dellert et al. 2020, CC BY 4.0). Its IPA was made from the
spelling by the authors' own rules, so this is agreement with another reading of the grammars, not with a speaker. Words with sha256 % 5 = 0
were kept apart and scored once (2026-12-22): **98.3%** of 179 words, 0.6% phone errors (without the folds of `tools/collapse_vep.py`:
14.5%). On the other 819 (development part): 99.0% (98.2% before). Corrected from it: n before k and g is [ŋ], doubled
vowel letters are long vowels. The reference reads ng as [ŋː], as in Finnish; here it stays [ŋɡ].

Known gaps: a hard consonant before i or e of an ending (`norid` from `nor`) is not in the spelling and read soft, except the
allative -le.
