# Juǀʼhoan (`ktz`)

Rules in `data/rules/ktz.rules`: the spelling of 1994 with its 48 clicks (gǃ nǃ ǃh ǃʼ ǃʼh ǃx ǃk ...), the consonants with a second letter (tz tj tk kx dch), pressed (q), breathy (h),
glottalised (ʼ) and nasal (n) vowels (h and n belong to the vowel only when no vowel follows), ə before e i after clicks with x, k or ʼ. The letters of 1975 that differ are read too.

Source: Wikipedia "Juǀʼhoan language" (table of the three spellings with IPA).

**Score.** WikiPron, development part: **96.2%** of 106 entries with the folds of `tools/collapse_ktz.py` (raised letters written full), 53.8% without. Nearly all entries are
single letters and letter groups, not words, so this tests the table only.

## Known gaps

* Tones are not written; accents in a text are not read (their values are not in the source). Numbers are read in English (our choice, no source for the language says so): the language counts to three and adds.
* n before a consonant is taken for a nasal vowel, before a click for a nasal click: san-ǃa and sa-nǃa are not told apart.
* ə: the source says "after a consonant with a back vowel constraint" without a list; other consonants that may have it (ǃ ǁ, x, kx) keep a.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-23): **92.9%** of 28 words, 12.2% phone errors (without the folds of `tools/collapse_ktz.py`: 64.3%).
