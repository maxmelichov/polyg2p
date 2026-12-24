# Rutul (`rut`)

Rule file `data/rules/rut.rules`. Cyrillic orthography of 1990. къ `ɢ`, хъ `q`, кь `qʼ`, гъ `ʁ`, гӏ `ɣ`; a palochka after a vowel is
pharyngealisation (ыӏ `ɨˤ`). The Latin alphabet of Azerbaijan (2013, `qh` q, `q` ɢ, `gh` ɣ) is read as well.

**Score.** Reference: the ASJP list (CC BY 4.0; no length, tone or aspiration) and the Database of Semantic Shifts (CC BY 4.0) with the
spelling of Wiktionary (evaluation only) and of Daghestanian Loans (CC BY 4.0), joined by meaning (`tools/concept_gold.py`), so some pairs
are different words or forms. Only 10 words, too few to keep some apart: all were seen while the rules were checked. 6 of the 10 are read as
the reference has them after the folds of `tools/collapse_rut.py`.

In Latin words the palochka must be the real sign, `1` or `|`: a capital I is there the letter ı.

Not written: vowel length and stress. Stress follows the numerals transcribed in E. Chan's survey: a closed first syllable, else the second.

Sources: Wikipedia "Rutul language", the Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0), Russian "Рутульская письменность"; numerals: the same series
and E. Chan's survey. Numbers above 30 with a remainder follow 21 къанна са; a speaker should check them. From 1,000,000 on the digits are read.
