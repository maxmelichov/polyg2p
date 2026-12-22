# Kumyk (`kum`)

Rule file `data/rules/kum.rules`: Cyrillic, from the phoneme and letter tables of the published descriptions. Checked by reading 159 Tatoeba
sentences and the numbers up to a million.

**Score.** Reference: Savelyev and Robbeets 2020 (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **88.9%** of 27 words, 7.8% phone errors (without the folds of
`tools/collapse_kum.py`: 48.1%). On the other 104 (development part): 92.3%. Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words.

Known gaps: нг is always `ŋ`, also where a suffix in г follows н; stress is always final, without the unstressed question particle -мы
and person endings. A native check of в (`β`, as in the source; `v`/`w` elsewhere) and of these endings is wanted.
