# Telugu (`te`)

Rules only (`src/te.rs` on the shared Dravidian reader `src/dravid.rs` and `src/indic.rs`). Notation is
espeak-ng's (`c ɟ` for the palatal stops, `ɾ r`, `ʈ ɖ ɳ ɭ`, `ʃ ʂ s`).

## Rules

* The virama is written, so the inherent vowel `a` is always read; no deletion. The script has the voiced
  stops as letters, so there is no voicing rule.
* Doubled letters are one long consonant (`చట్టము ʈː`), except `ర్ర`, the trill `r`; `ళ్ల` is `ɭː`.
* `ం` is the homorganic nasal before a stop (`ఇంకొక ŋk`), `m` word-finally; `ృ` is `ɾu`; `ౘ ౙ` are read as `చ జ`.
* Stress on the first syllable (espeak writes secondary stress too; not written here).

## Accuracy vs Wiktionary (WikiPron `tel_telu_broad.tsv`, 5 110 words after the letters-only filter)

`tools/collapse_te.py` (shared with `kn`, `ml`) merges vowel-quality pairs, glide marks, `ɾ/r`, palatal affricate
spellings, aspirate spelling, gemination spelled `ː` or doubled; it does NOT merge vowel length.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 98.9% | 0.2% |
| espeak-ng | 78.3% | 4.1% |

No Telugu frequency list in wordfreq. Rules tuned on this list (a few choices: `ర్ర`, `ళ్ల`, `ౘ`); no held-out
split. Remaining misses are gold entries with a shortened vowel (`ఈసా`) and the `ౘ` letter read as `ts` in the gold
(the rules read it `tʃ`).
