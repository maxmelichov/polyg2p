# Urak Lawoi' (`urk`)

Rules in `data/rules/urk.rules`: the Thai spelling of Mahidol University and its older variants. `กฺ ยฺ` are ɡ ɟ, last `ยจ ยฮ` jʔ jh, short vowel signs at the end have ʔ, an
unwritten o is put before a last consonant. Stress on the penult, on the last syllable when the penult has ə. Numbers after Hogan.

**Score.** Reference: the Wiktionary list of WikiPron, `urk_thai_broad`, development part only (493 words): **91.3%** of words, 3.5% phone errors; 99.8% with the folds of
`tools/collapse_urk.py` (last c s or jʔ jh for the same letters, ɨ or ə, the first ʔ). The held-out part was not scored.

Sources: Thai Wikipedia "ภาษาอูรักลาโวยจ"; Wikipedia "Urak Lawoi' language"; Hogan, "Urak Lawoi': basic structures and a dictionary" (1988).

## Known gaps

* The lowered vowels of closed syllables (ʌ ɪ ʊ) are not shown. Thai loans with other Thai letters or tones, and the Latin spelling, are not covered.
* An unwritten o inside a word is only found before the last consonant. No word for zero, the decimal sign or %.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **99.3%** of 135 words, 0.2% phone errors (without the folds of `tools/collapse_urk.py`: 89.6%).

0 is read in Thai; this is our choice, no source for the language says so.
