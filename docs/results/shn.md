# Shan (`shn`)

Rules in `data/rules/shn.rules`: the reformed Shan form of the Myanmar script, which writes every sound. A consonant without a vowel sign has a; ူ ိူ and the others
have other values before a final than alone; ၢႆ aːj, ႂ် aɰ. Tone signs: none ˨˦, ႇ ˩, ႈ ˧˧˨, း ˥, ႉ ˦˨ˀ, ႊ ˧˦˧. Numbers to a million.

**Score.** Development part of WikiPron `shn_mymr_broad` (2,080 words): 76.8% of words, 98.3% with the two folds of `tools/collapse_shn.py` (s and sʰ, the glottal end of ႉ),
0.8% phone errors. The list is made by a table of the English Wiktionary from the spelling, so this measures the agreement of two rule sets, not speech.

Sources: Wikipedia "Shan alphabet", "Shan language", in Thai "ภาษาไทใหญ่" (the word for a million); Wiktionary (clusters ၵျ ၶျ သျ, number words); P. Hopple in Chan's numeral systems.

## Known gaps

* The unstressed first syllable of Burmese loans is ə (Wikipedia) and is written here as a with the rising tone. No word for `%`, `&`, or the decimal separator.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **97.3%** of 524 words, 1.3% phone errors (without the folds of `tools/collapse_shn.py`: 72.7%).
