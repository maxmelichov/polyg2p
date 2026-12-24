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
| all gold words, uniform (2026-12-23) | 99.3% | 0.1% |
| espeak-ng | 79.9% | 3.6% |

No Telugu frequency list in wordfreq. Rules tuned on this list (a few choices: `ర్ర`, `ళ్ల`, `ౘ`); no held-out
split. Remaining misses are gold entries with a shortened vowel (`ఈసా`). The letters `ౘ ౙ` are read ts, dz, as the
gold does and te.wikipedia.org states (pages ౘ, ౙ). The same pages say that plain `చ జ` have these values too before a, u, o in words of
Telugu origin (`చదువు`); the spelling does not show which words these are and the gold does not mark it, so they are read c, ɟ.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py te --all`).

`ˈ` is written before the first vowel (espeak placement).

## Numbers and symbols

`cardinal()` returns real number words (tens + unit as two words, `నూట` / `వందల`, `వేలు`, `లక్షలు`, `కోట్లు`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

A Roman numeral of two letters or more after a name is read as a number (`లూయిస్ XVI`, 2026-12-23).

## 2026-12-23: faults of the text pass

కి.గ్రా. కిలోగ్రాములు. A list of numbers with spaces stays apart (`7 12 100 205`); `2 500` is one number.
