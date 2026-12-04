# Kannada (`kn`)

Rules only (`src/kn.rs` on the shared Dravidian reader `src/dravid.rs`). Notation is espeak-ng's (`ɐ` inherent
vowel, `c ɟ`, `ɾ`, `ʈ ɖ ɳ ɭ`).

## Rules

* The virama is written: the inherent vowel `ɐ` is always read, nothing is deleted; voiced stops are letters,
  so there is no voicing rule.
* Doubled letters are one long consonant (`ಹುಚ್ಚು hutʃːu`); `ಂ` is the homorganic nasal before a stop, `m`
  finally; `ಱ` is `r`, `ೞ` is read as `ಳ`; `ೃ` is `ɾu`. Stress on the first syllable.

## Accuracy vs Wiktionary (WikiPron `kan_knda_broad.tsv`, 1 707 words after the letters-only filter)

`tools/collapse_kn.py` is the Telugu collapse (vowel-quality pairs, glide marks, `ɾ/r`, palatal affricate spellings,
gemination spelled `ː` or doubled; vowel length is kept).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 99.4% | 0.2% |
| espeak-ng | 62.8% | 6.9% |

The list is small (1 707 words) and the rules are close to a letter table, so the number is mostly a check
that the table is right. No Kannada frequency list in wordfreq; no held-out split.
Weak: final `ɐ` after a consonant is `ə` in some gold entries (merged by the collapse), `ಕ್ಷ` is `kʂ` in the
gold and `kʂ` here; digits stay digits.
