# Sinhala (`si`)

Rules only (`src/si.rs`; Sinhala's block layout differs from the other abugidas, so it has its own decoder).
Notation is espeak-ng's.

## Rules

* The al-lakuna is written, so the inherent vowel is read wherever it shows: `ɐ` in the first syllable and `ə`
  after it (espeak's pattern). The `a` / `ə` choice is lexical in Sinhala and the gold mixes them, so the
  collapse merges `ɐ ə a` and it is not scored.
* Prenasalised letters `ඟ ඦ ඬ ඳ ඹ` are `ŋɡ ɲdʒ ɳɖ nd mb`; aspirates (`ඛ ඝ ඡ ඣ ඨ ඪ ථ ධ ඵ භ`) are the plain stops;
  `ෂ ශ` are `ʃ`; `ණ ළ` are read `n l` (the gold writes `n l`); a doubled consonant is long (`ස්ස sː`).
* Stress on the first syllable (espeak writes secondary stress too; not written here).

## Accuracy vs Wiktionary (WikiPron `sin_sinh_broad.tsv`)

**Indicative only: the broad list has just 378 words after the letters-only filter (< 500).**
`tools/collapse_si.py` merges `ɐ ə a`, prenasalisation spellings, glide marks, `ɾ ɹ r`, gemination spelled
`ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all 378 broad gold words, uniform | 88.1% | 2.5% |
| the 621-word narrow list, same rules and collapse | 85.8% | 2.5% |
| espeak-ng, broad / narrow | 82.0% / 83.4% | 3.4% / 3.2% |

Rules tuned on these lists (the `ණ ළ` choice was set by measuring); no held-out split; espeak is close, so
the gap is small.

Weak: the `a` / `ə` split and the `u / o` pairs in the gold (`ඔද` is `uda`) are lexical; `ඥ`, `ඏ ඐ` and
other rare letters; the vowel `ඇ` vs `ඈ` length.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py si --all`).

`ˈ` is written before the first vowel (espeak placement).

## Numbers and symbols

`cardinal()` returns real number words (tens stem + unit (`විසි එක`), hundreds as one word (`දෙසිය`), `දහස`, `ලක්ෂ`, `කෝටි`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits (and the sentence-final danda) need the shared tokenizer: `indic::ascii_digits` is the
conversion, but `text.rs` does not call it yet.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
