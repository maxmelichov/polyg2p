# Khiamniungan Naga (`kix`)

Rules in `data/rules/kix.rules`, Patsho spelling: `ü` ə, `ch j` tʃʰ tʃ, `ts tsh` ts tsʰ, a final `h` ʔ, four tones behind the syllable. Numbers `tshìekǖ tsāk`, `khèi`, `tsūm tsāk`.

**Score.** Word list of the English Wiktionary (WikiPron), development part only, no test score taken here: **87.5%** of 3405 words, 2.6% phone errors.
Without the folds of `tools/collapse_kix.py` 0.0%: the list writes the tones in superscript digits and wavers between ɪ i, ʊ u, ɛ e, ɔ o, ɑ a.

Sources: Wikipedia "Patsho Khiamniungan" (alphabet with IPA, tones, numbers).

## Known gaps

* `s` is s in about two thirds of the listed words and ʃ in the others (the alphabet table has ʃ); s is written. `sh` ʃʰ is not written.
* `ng` between vowels is read ŋ of the second syllable; the list also has it at the end of the first. The number between tens and units (`kǖ`)
  is known from 11 to 19 and 21 only.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **85.9%** of 835 words, 2.7% phone errors (without the folds of `tools/collapse_kix.py`: 0.0%).
