# Hunsrik (`hrx`)

Rules in `data/rules/hrx.rules`: the German-based spellings of southern Brazil (Altenhofen; Boll). `b d g` are p t k, initial `p t k` have breath, d between vowels is a tap, r is
silent before most consonants, `ö ü` are e i. Numbers from 0 to millions (`finnef un zwanzich`).

**Score.** Reference: the English Wiktionary list (WikiPron `hrx_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **74.5%** of 1631
words, 6.9% phone errors with the folds of `tools/collapse_hrx.py`; 51.6% and 13.8% without them.

Stressed `ea` is [eːɐ] (`Weat`, `mea`, `Tea`): Altenhofen and others, "Fundamentos para uma escrita do Hunsrückisch falado no Brasil", Contingentia 2 (2007),
https://seer.ufrgs.br/index.php/contingentia/article/view/3867.

Sources: Wiktionary "Appendix:Hunsrik pronunciation" and its number list; Wikipedia "Hunsrik", "Standard German phonology" (stress of prefixes).

## Known gaps

* `oo` is read [oː], as in the word list (`Boot`, `Moos`); in the spelling of Altenhofen and others it is always the open [ɔː] (`Froo`, `Tooch`). The two spellings cannot be told apart by one word.
* Stress and vowel length of loanwords (`Kabock`, `Politik`).
* The Portuguese-based spelling (Wiesemann) is not read.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **73.9%** of 371 words, 6.7% phone errors (without the folds of `tools/collapse_hrx.py`: 51.5%).
