# Kyrgyz in Arabic letters (`ky-arab`)

`data/rules/ky-arab.rules` respells the Arabic alphabet used in China in Cyrillic, and `ky` reads the result with its numbers. All vowels are
written; only ى stands for both и and ы, and the file decides from the vowel before it, from ق ع against ك گ, and from the next vowel.
No transcriptions exist for this script: `unmeasured`.

Checked 2026-12-22 on 2,026 words with the Arabic spelling Wiktionary gives for them: 1,964 (96.9%) get the same reading as the
Cyrillic word in `ky`. The rules were tuned on this list, so it is a development figure. Most of the rest are short words with ى as the only
vowel (тың, жыт), which are read with и.
