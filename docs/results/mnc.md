# Manchu (`mnc`)

Rules in `data/rules/mnc.rules` for the Manchu script and for the Möllendorff transliteration. Plain and aspirated stops (b [p], p [pʰ]), uvulars
before a o ū, palatals before i, ngg as a long ŋ, the letters for Chinese loans. No stress: the old descriptions disagree. Numbers are the
Manchu ones (`tofohon` for 15, `tumen` for 10,000).

**Score.** Reference: WikiPron, Manchu, narrow (evaluation only), development part, 1,232 words: **99.6%**, 0.1% phone errors (90.7% without the fold of
`tools/collapse_mnc.py`, one letter for x and χ).

Sources: Wikipedia "Manchu language" and "Manchu alphabet"; English Wiktionary "Manchu transliteration" and its pronunciation module.

## Known gaps

* The reference is mostly written by a program from the spelling, so the score says that the letters are read the same way, not how Manchu was
  spoken.
* e after y is ə here; Wikipedia also gives [e]. No word for zero was found: a lone 0 is read in Mandarin (our choice, no source for the language says so).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **98.9%** of 267 words, 0.4% phone errors (without the folds of `tools/collapse_mnc.py`: 91.4%).
