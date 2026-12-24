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

6 are read in English; this is our choice, no source for the language says so.

## 2026-12-23

Development words 75.9% -> **82.9%**, PER 4.0% -> 2.4% (unseen third 74.3% -> 78.9%; the list has long rows of forms of one word, so the unseen part is not independent). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* *r* after a single *a* and before a consonant is `ɐ̯` (*schwarz, varzich*), silent after *aa*; *ge- be-* also before *bh gh* (*aagebhalde*); schwa in *-escht*, *-zich*, and in *me se re*.
* 0 is *null*, the word of Standard German; no source at hand for it.
* Left: *aa* as `aː` in some words (*Daadi, glaawe*), the stem *bed-* after *aa- aage-*, *siww-* with `iː`.
