# Jingpho (`kac`)

Rule file `data/rules/kac.rules`; the sources are named at its top.

**Score.** Reference: Sun 1991 and Sagart et al. 2019 (CC BY 4.0) with the spelling of Satterthwait-Phillips 2011 (CC BY 4.0). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **97.8%** of 45 words, 0.6% phone errors (without the folds of
`tools/collapse_kac.py`: 0.0%). On the other 163 (development part): 94.5% (93.9% before). Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words. Tones and the final glottal stop, which the spelling does not write, are not
counted.
