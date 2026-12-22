# Pennsylvania German (`pdc`)

Rules in `data/rules/pdc.rules`: the Buffington-Barba spelling. `aa` ɔː, `w` v, `b d g` voiceless at the end, `g` between vowels j, `ch` ç or x, `-er` ɐ, schwa in `be- ge-` and in the
endings. Numbers from 1 to the millions (`eens un zwansich`; `Million` with the sound of Standard German).

**Score.** Reference: the English Wiktionary list (WikiPron `pdc_latn_broad`), development part only (words with sha256 % 5 = 0 kept apart, not scored yet): **75.9%** of 328
words, 4.0% phone errors with the folds of `tools/collapse_pdc.py`; 48.2% and 11.1% without them.

Sources: ancest4.com/Tim, "Pennsylvania Dutch Dialect: Pronunciation"; Wikipedia "Pennsylvania Dutch language"; M. Louden in E. Chan, Numeral systems of the world.

## Known gaps

* Long vowels before one final consonant are not written and read short.
* The English-based spelling (`tayklich`) is not read.
* Many words of the list are forms of a few verbs and adjectives, so its score says less than its size.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **75.3%** of 77 words, 4.8% phone errors (without the folds of `tools/collapse_pdc.py`: 51.9%).
