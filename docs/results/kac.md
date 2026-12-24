# Jingpho (`kac`)

Rule file `data/rules/kac.rules`; the sources are named at its top.

**Score.** Reference: Sun 1991 and Sagart et al. 2019 (CC BY 4.0) with the spelling of Satterthwait-Phillips 2011 (CC BY 4.0). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **97.8%** of 45 words, 0.6% phone errors (without the folds of
`tools/collapse_kac.py`: 0.0%). On the other 163 (development part): 94.5% (93.9% before). Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words. Tones and the final glottal stop, which the spelling does not write, are not
counted.

Numbers: Dai Qingxia's list (Chan, "Numeral Systems of the World's Languages"). Tone signs, which the spelling allows (`á à â`), are read where they are written:
https://zh.wikipedia.org/wiki/景颇语. No word for zero.

0 and the numbers above 99,999,999 are read in Burmese; this is our choice, no source for the language says so.

Thousands (`hkying mi`, `mun`, `sen`, `wan`, `ri`): O. Hanson, *A grammar of the Kachin language* (1896), § 35. From 100,000,000 on numbers are read in Burmese.
