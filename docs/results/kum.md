# Kumyk (`kum`)

Rule file `data/rules/kum.rules`: Cyrillic, from the phoneme and letter tables of the published descriptions. Checked by reading 159 Tatoeba
sentences and the numbers up to a million.

**Score.** Reference: Savelyev and Robbeets 2020 (CC BY 4.0) with the spelling of the English Wiktionary (evaluation only). Words with
sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **88.9%** of 27 words, 7.8% phone errors (without the folds of
`tools/collapse_kum.py`: 48.1%). On the other 104 (development part): 92.3%. Words and transcriptions were joined by meaning
(`tools/concept_gold.py`), so a few pairs are different words.

**Stress.** Last syllable, but before the predicative endings -ман -сан -быз -сыз -дыр and the question -мы (`бара́ман`, `ишчи́мен`, `къуму́къбуз`), before the
negation -ма in the past and the imperative (`ба́рмадым`, `ге́лмесин`), and on it in the present and future (`барма́йман`, `барма́слар`): the accents and
statements of N. K. Dmitriev, Grammatika kumykskogo jazyka (Moscow and Leningrad 1940, https://altaica.ru, pp. 44-46, 93-109, 119). 38 forms of his tables were tried, 36
come out as he marks them or states the rule. The reference above has no stress. Of the 1,362 Kumyk headwords of the English Wiktionary none
gets another stress than before.

Known gaps: нг is always `ŋ`, also where a suffix in г follows н; a word of two syllables in -ман -сан is read as a noun, and
-быз after a vowel (`барабыз` "we go" or "our ...") and -сыз outside the tenses (`хабарсыз` "without") have final stress, since the spelling does not tell them apart. The causative in -дыр of three syllables (`ойлашдыр`) is read like a predicate, with the stress before it. A native check of в (`β`, as in the source; `v`/`w` elsewhere) and of these endings is wanted.
