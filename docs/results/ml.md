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

## Accuracy vs Wiktionary (WikiPron `mal_mlym_broad.tsv`, 9 455 words after the letters-only filter)

`tools/collapse_ml.py` is the Telugu collapse (vowel-quality pairs including `ɨ/u`, glide marks, `ɾ/r`, palatal
affricates, gemination spelled `ː` or doubled); voicing and vowel length are not merged.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 90.5% | 1.5% |
| espeak-ng | 60.1% | 6.9% |

No Malayalam frequency list in wordfreq (`--top` is empty), so no frequency-weighted number. Rules tuned on
this list; no held-out split.

Weak: the gold writes a palatalised long `kʲː` before `u` in some verbs (`അടിക്കുക`), not modelled; the
voicing of a final `ത്/ട്` (`അത് adu` but `അതത് adatu`) is lexical; `ദ്ധ` / `ന്ത` details; the ZWNJ vowel
(`ഇദ്‌രീസ്`) is dropped by the decoder; digits stay digits.
