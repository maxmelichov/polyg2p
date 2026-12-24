# Karachay-Balkar (`krc`)

Rule file `data/rules/krc.rules`: Cyrillic, both spellings (Karachay дж нъ, Balkar ж нг), from the published phoneme tables and notes on the
letters. Checked by reading Tatoeba sentences and the numbers up to a million.

**Score.** Reference: Savelyev and Robbeets 2020 (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 9 words, 0.0% phone errors (without the folds of
`tools/collapse_krc.py`: 55.6%). On the other 28 (development part): 92.9%. Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words.

**Stress.** Last syllable, but not on the predicative affixes -ма -са -ды -быз -сыз -дыла (Kh. M. Sylpagarov, Osobennosti stroja karachaevo-balkarskogo jazyka,
Karachaevsk 1999, https://altaica.ru, p. 8). They are found after the tense endings -гъан -й -лыкъ -маз, after `тюл` "not", and -быз after a consonant:
`болгъа́нды`, `ишле́йди`, `къарна́шбыз`. In 5,060 words of the Karachay-Balkar Wikipedia 109 change, 59 forms, all of them such verbs.

Known gaps: у is `w` beside a vowel by position (тау, суу, джууукъ); Karachay final б is read `p`; loans with an initial ю ё are read as
native words (`y`, `ø`); stress is final also
in forms that look like another word (`бара́ды` "goes", `къара́ды` "is black", but `къарады́` "looked": all three are read with final stress). All of these should be heard by a native speaker.
