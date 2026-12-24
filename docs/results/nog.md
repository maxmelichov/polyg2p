# Nogai (`nog`)

Rule file `data/rules/nog.rules`: Cyrillic, from the published phoneme tables; к г are uvular beside back vowels, which the alphabet has not
shown since 1944. Checked by reading Tatoeba sentences and the numbers up to a million.

**Score.** Reference: Savelyev and Robbeets 2020 (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 21 words, 0.0% phone errors (without the folds of
`tools/collapse_nog.py`: 66.7%). On the other 88 (development part): 96.6%. Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words.

Known gaps: stress is always final, also before the endings that are unstressed in Kumyk and Karachay-Balkar: no source that says so for Nogai was found
(L. Sh. Arslanov, Yazyk karagashej-nogajtsev, 1991, altaica.ru, does not speak of stress), and they are not taken from a relative; в is `v` only at the start of a word, so loans with в inside get `w`; ж is read `ʒ`.
