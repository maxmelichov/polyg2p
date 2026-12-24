# Classical Armenian (`xcl`)

Rule file `data/rules/xcl.rules`; the sources are named at its top.

**Score.** Reference: [IE-CoR](https://github.com/lexibank/iecor) (Heggarty et al. 2023, CC BY 4.0), transcribed by the expert for the
language. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **91.4%** of 35 words, 2.4% phone errors (without the
folds of `tools/collapse_xcl.py`: 25.7%). On the other 128 (development part): 91.4% (89.1% before). The transcription is
the later reading of the church and school; the sound changes that lead to it from the fifth century (ղ, խ, ւ, initial ե and ո, է) are
folded, so what is tested is the rest, above all the unwritten ə. Corrected from it: no ə between r or l and a final m (ջերմ).

Changed since: the marks `՛ ՞ ՜` inside a word cut it in two; now `՛` is the stress and the other two are passed over. Four compounds with an early stress added
(`նո՛յնպէս`, Armenian Wikipedia "Գրաբար"). Known gaps: no word for 0, which is read in Modern Armenian; the later school reading (`յ` h at the beginning, `ւ` v) is not given.
