# Karachay-Balkar (`krc`)

Rule file `data/rules/krc.rules`: Cyrillic, both spellings (Karachay дж нъ, Balkar ж нг), from the published phoneme tables and notes on the
letters. Checked by reading Tatoeba sentences and the numbers up to a million.

**Score.** Reference: Savelyev and Robbeets 2020 (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 9 words, 0.0% phone errors (without the folds of
`tools/collapse_krc.py`: 55.6%). On the other 28 (development part): 92.9%. Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words.

Known gaps: у is `w` beside a vowel by position (тау, суу, джууукъ); Karachay final б is read `p`; loans with an initial ю ё are read as
native words (`y`, `ø`); stress is always final. All of these should be heard by a native speaker.
