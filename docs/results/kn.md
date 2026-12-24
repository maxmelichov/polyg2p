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
Weak: final `ɐ` after a consonant is `ə` in some gold entries (merged by the collapse).

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py kn --all`).

`ˈ` is written before the first vowel (espeak placement).

## Numbers and symbols

`cardinal()` returns real number words (tens + unit as two words, hundreds as one word with a stem before a remainder, `ಸಾವಿರ`, `ಲಕ್ಷ`, `ಕೋಟಿ`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

The ordinal ending written after a space (`15 ನೇ`) is read with the numeral, as `15ನೇ` is (2026-12-23). So are ರ and ರಲ್ಲಿ after a space. Before
the case endings ರ, ರಲ್ಲಿ, ರಿಂದ, ರವರೆಗೆ, ಕ್ಕೆ the final u of the numeral drops (`5ರ` ಐದರ, `2010 ರಲ್ಲಿ` ...ಹತ್ತರಲ್ಲಿ) and ಸಾವಿರ, ಲಕ್ಷ take ದ, as in their genitive ಸಾವಿರದ (`2000ರಲ್ಲಿ` ಎರಡು ಸಾವಿರದಲ್ಲಿ).

## 2026-12-23

- `1,000 ನೇ`: the ordinal ending joins a grouped number, with or without a space.

## 2026-12-23: faults of the text pass

ರಂದು joins a number.
