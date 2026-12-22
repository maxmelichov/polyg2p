# Kyrgyz in Arabic letters (`ky-arab`)

`data/rules/ky-arab.rules` respells the Arabic alphabet used in China in Cyrillic, and `ky` reads the result with its numbers. All vowels are
written; only ى stands for both и and ы, and the file decides from the vowel before it, from ق ع against ك گ, and from the next vowel.

**Score.** Reference: Wiktionary's transcriptions of the word in the main script (evaluation only). Words with sha256 % 5 = 0 were kept
apart and scored once (2026-12-22): **93.9%** of 147 words, 1.5% phone errors (without the folds of `tools/collapse_ky_arab.py`: 64.6%). On
the other 595 (development part): 93.1%. The Arabic spellings are those of Wiktionary, and the rules were tuned on all of
them against the reading of `ky`, so the test words are not new to the file; the transcriptions are.

Checked 2026-12-22 on 2,026 words with the Arabic spelling Wiktionary gives for them: 1,964 (96.9%) get the same reading as the
Cyrillic word in `ky`. The rules were tuned on this list, so it is a development figure. Most of the rest are short words with ى as the only
vowel (тың, жыт), which are read with и.
