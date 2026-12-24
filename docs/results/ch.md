# Chamorro (`ch`)

Rules in `data/rules/ch.rules`, Guam and Northern Marianas spellings. `a` is æ, `å` ɑ, `ch` t͡s, `y` d͡z, `gu`/`ku` before a vowel ɡʷ/kʷ, the
apostrophe ʔ. Stress on the penult unless an accent is written. Numbers are the Spanish-based ones in daily use.

The accented letters of the Guam spelling (`ǻ` too) carry the stress: *Utugrafihan CHamoru Guåhan*, 3rd edition 2026.

Sources: Wikipedia "Chamorro language"; E. Chan's "Numeral Systems of the World's Languages" (Numeralbank copy); Wikivoyage, Chamorro phrasebook; Chamorro Wikipedia (sientos, miyon).

## Scores

Indicative only: 28 Wiktionary entries. There is no collapse file.

`tools/eval_rules.py ch`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ch.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_ch | dev (23) | polyg2p | 82.6% / 4.6% | 82.6% / 4.6% | 100.0% of 4 |
| wikt_ch | test (5) | polyg2p | 80.0% / 7.1% | 80.0% / 7.1% | 100.0% of 1 |

## Known gaps

* Texts that write `a` for `å` lose the difference between æ and ɑ.
* Unstressed vowels are not reduced (the descriptions give ə i u); the antepenult stress of reduplicated verbs is only read when written.
