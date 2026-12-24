# Hadza (`hts`)

Rules in `data/rules/hts.rules`: the spelling of Miller and Anyawire. Clicks `c q x` ǀ ǃ ǁ, plain, aspirated, nasal and glottalised; ejectives `bb zz jj gg
dl`; `mb nd ng` voiceless stops after a nasal; a glottal stop between two vowels; `y w` between vowels silent next to i e / u o. No stress is marked.

Numbers: Hadza to 5, then the Swahili-based words of the source to 19, Swahili from 20 on.

**Score.** Reference: WikiPron, broad (`hts_latn_broad`), a list made largely in the same spelling. Development part, 271 words: 74.9% broad, 6.0% phone
errors; with the folds of `tools/collapse_hts.py` 90.0% / 2.5%.

Sources: Wikipedia "Hadza language"; Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Hadza" (B. Sands).

## Known gaps

* The spelling is a proposal, not in daily use. `f` is fʷ as in the source, f in the list; a first `n` before a stop is not marked as syllabic.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **93.1%** of 58 words, 2.0% phone errors (without the folds of `tools/collapse_hts.py`: 72.4%).
