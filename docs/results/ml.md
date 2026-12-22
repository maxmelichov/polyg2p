# Malayalam (`ml`)

Rules only (`src/ml.rs` on the shared Dravidian reader `src/dravid.rs`). Notation is espeak-ng's (`ɐ` inherent
vowel, `ɨ` for the closing chandrakkala, `c ɟ`, `ɾ r`, `ɻ ɭ ɳ`, `ʈ ɖ`).

## Rules

* The inherent vowel `ɐ` is always read; a word-final `്` is `ɨ` (`കടുപ്പ് kɐɖupːɨ`); chillu letters
  `ൺ ൻ ർ ൽ ൾ ൿ` are bare consonants.
* The stops `ക ച ട ത പ` voice between vowels (`അട്ടുക ɐʈːuɡɐ`, `ആചരിക്കുക`), and stay voiceless word-initially, when
  doubled and in clusters (`അങ്കം ɐŋkɐm`); `ണ്ട` is the one voiced cluster (`അണ്ടി ɐɳɖi`).
* `ം` is homorganic before a stop and `m` finally; `ന` is dental `n̪` before a dental stop; `ഴ ɻ`, `ള ɭ`,
  `റ r`, `ര ɾ`, `ഫ f`; stress on the first syllable.

## 2026-12-22: palatal kk

The `ക്ക` of the verb endings `-ിക്കുക -ിക്കും -ിക്കുന്നു -യ്ക്കുക` is palatal, `kːj` (`ചിരിക്കുക ciɾikːjuɡɐ`): Wiktionary has it in 380 of its 416 words with `ിക്കു` and in all 49 with `യ്ക്കു`. The noun-initial `ക്ക` of `അടിക്കുറിപ്പ്` is not.

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 9 455 (tuned on) | 91.0% | 94.6% | 60.1% |

## Accuracy vs Wiktionary (WikiPron `mal_mlym_broad.tsv`, 9 455 words after the letters-only filter)

`tools/collapse_ml.py` is the Telugu collapse (vowel-quality pairs including `ɨ/u`, glide marks, `ɾ/r`, palatal
affricates, gemination spelled `ː` or doubled); voicing and vowel length are not merged.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 94.6% | 0.9% |
| espeak-ng | 60.1% | 6.9% |

No Malayalam frequency list in wordfreq (`--top` is empty), so no frequency-weighted number. Rules tuned on
this list; no held-out split.

Weak: the
voicing of a final `ത്/ട്` (`അത് adu` but `അതത് adatu`) is lexical; `ദ്ധ` / `ന്ത` details; the ZWNJ vowel
(`ഇദ്‌രീസ്`) is dropped by the decoder.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py ml --all`).

Changes: a legacy chillu (consonant + chandrakkala + ZWJ, `അവന്‍`) at word end is a bare consonant like `ൻ` and adds no closing vowel;
`ന്റ` is `ndr` (`എന്റെ`); `ˈ` is written before the first vowel.

`ന്ത` is voiced `n̪d̪` (`എന്ത് en̪dɨ`, `പന്ത്`, `സന്തോഷം sɐn̪doːʂɐm`), as spoken: the dental stop voices after the
dental nasal, like `ന്റ` `nd`. The reference list scored on this page writes it voiceless, so those words now count as errors on that
list. `മ്പ ങ്ക ഞ്ച` and the aspirate `ന്ഥ` stay voiceless (`കമ്പനി kɐmpɐni`).
`റ്റ` after a vowel is the geminate alveolar stop `tː` (`കാറ്റ് kaːtːɨ`, `പറ്റി pɐtːi`), not `rː`.

## Numbers and symbols

`cardinal()` returns real number words (compounding: tens + unit in one word (`ഇരുപത്തിയൊന്ന്`), hundreds with a stem (`നൂറ് / നൂറ്റി`), `ആയിരം`, `ലക്ഷം`, `കോടി`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
