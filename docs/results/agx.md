# Aghul (`agx`)

Rule file `data/rules/agx.rules`. Cyrillic orthography of 1990. Strong consonants by doubling, къ
`qː`, хъ `q`, кь `qʼ`; гӏ and the palochka alone `ʕ`, гьӏ `ʢ`, хӏ `ħ`; after a vowel the palochka is pharyngealisation (аӏ `aˤ`).

**Score.** Reference: the ASJP list (CC BY 4.0; no length, tone or aspiration) and the Database of Semantic Shifts (CC BY 4.0) with the
spelling of Wiktionary (evaluation only) and of Daghestanian Loans (CC BY 4.0), joined by meaning (`tools/concept_gold.py`), so some pairs
are different words or forms. Only 9 words, too few to keep some apart: all were seen while the rules were checked. 7 of the 9 are read as
the reference has them after the folds of `tools/collapse_agx.py`.

Not written: aspiration and stress. Stress is on the second syllable, "sometimes on the first" (Russian Wikipedia, "Агульский язык").

Sources: Wikipedia "Aghul language", letter chart of Omniglot; numerals: Omniglot (after Mazanaev 2012), whose example 1957 is reproduced
exactly. 81-99 use якьукъанна (80 = 4 x 20) by analogy.

**Searched for transcriptions, 2026-12-22.** The English Wiktionary (extract of kaikki.org) has 12 entries, none with IPA. Of the word lists
of github.com/lexibank, asjp, dagloans, datsemshift have the language, with one form for each word (a transcription or a spelling, not
both); daniellinguafrancas, diacl, tjukabodyobject were not opened. PHOIBLE has no inventory.
