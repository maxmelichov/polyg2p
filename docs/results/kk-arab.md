# Kazakh (Arabic) (`kk-arab`)

Rule file `data/rules/kk-arab.rules`; the sources are named at its top.

**Score.** Reference: Wiktionary's transcriptions of the word in the main script (evaluation only). Words with sha256 % 5 = 0 were kept
apart and scored once (2026-12-22): **51.9%** of 308 words, 14.6% phone errors (without the folds of `tools/collapse_kk_arab.py`: 2.9%). On
the other 1323 (development part): 52.8%. The Arabic spellings were made from the Cyrillic ones by the published letter table, 96 are
Wiktionary's own. On the same words the Cyrillic file reaches 56.2% on the development part; the page of [kk-latn](kk-latn.md) says what the
Arabic spelling leaves open.

2026-12-23. A word whose ە is followed by ا و ق ع is a loan or a compound, so its first ا و stay а о (انتەننا антенна, گازەتا); يۋ after a consonant is ю (ابسوليۋت), and ە is э in the
shapes that only loans have, as in [kk-latn](kk-latn.md). Same reading as `kk`: 91.3% (89.8% before) on the 8,000 most frequent words of seven articles of the Kazakh Wikipedia, 88.4%
(83.8%) on the 1,579 development words. Against the reference itself: 68.7% before, 69.3% after. Left: loans of two syllables with ە only (كادەت кадет is read with ә).
