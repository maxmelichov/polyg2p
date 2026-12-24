# Lamboya (`lmy`)

Rules in `data/rules/lmy.rules`. `ɓ ɗ ĵ` implosives, `j` ɟ, `ny ng`. A stressed vowel is long before a single consonant and at the end of a monosyllable; a double consonant only shows a short vowel. Stress on the first syllable of the stem (after ka- ha- pa- in longer words).

**Score.** WikiPron `lmy_latn_narrow`, development part (98 words, evaluation only): **91.8%** of words, 2.1% phone errors with the folds of `tools/collapse_lmy.py` (double consonants, preglottalization); 60.2% and 9.3% without them.

Sources: A. Verdizade, "Selected topics in the phonology and morphosyntax of Laboya" (Stockholm University, 2019); Chan, "Numeral Systems of the World's Languages" (Numeralbank copy).

## Known gaps

* Stems and prefixes are told apart by form only (`kokoka`, `pahalai` are missed).
* Whether 2 counted alone (`duda`) has ɗ, as the short `ɗo` does, is not known; no word for zero or the million.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **87.1%** of 31 words, 2.6% phone errors (without the folds of `tools/collapse_lmy.py`: 71.0%).

0 is read in Indonesian; this is our choice, no source for the language says so.
