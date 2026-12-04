# Tagalog (`tl`, also `fil`, `tgl`)

Rules only (`src/tl.rs`), no lexicon. The spelling is phonemic apart from the glottal stop and the
stress, which it does not write. The module writes a glottal stop word-initially before a vowel, after
a hyphen or apostrophe and between two vowels (`paalam` paʔˈalam, `tao` tˈaʔo, `mag-aral`), not after `i`
(`abogasia`) or between `ae`; the word-final glottal stop of the words that have one is unmarked and not
predicted. `ng` `ŋ`, `ñ` `ɲ`, `r` `ɾ`, `y` `j`, `n` before `k g` `ŋ`, `mga` read `maŋˈa`, loan letters
`c ch ll sh ts f j q v x z` by their Spanish/English values.

espeak-ng has no Tagalog or Filipino voice, so there is no baseline and no notation to copy: the symbols
are standard IPA, `ˈ` before the stressed vowel.

## Accuracy vs Wiktionary (WikiPron `tgl_latn_broad.tsv`)

`tools/eval_acc.py tl --no-espeak` with `tools/collapse_tl.py`: the final `ʔ` is dropped on both sides,
the gold's `iya`/`uwa` -> `ia`/`ua` glide dropping is folded, stress is not in the gold.

| set | polyg2p word acc | PER |
|---|---|---|
| top 20k frequent words found in the gold (8 353, frequency-weighted; `wordfreq` maps `tl` to `fil`) | 98.8% | 1.7% |
| all lower-case gold headwords (21 492, uniform) | 96.7% | 0.5% |

Phones only: **stress is unmeasured here.** Tagalog stress is lexical and not in the spelling; the module
puts it on the penultimate syllable (the default; in the narrow file, where the stressed vowel is
lengthened, 85% of the words that show one are penultimate). The final-stressed words (`mahal`, `bukas`)
are therefore wrong, and the stress-contrastive pairs (`BASa` / `baSA`) are not told apart. That is the
main weakness of this module: a stress lexicon (or the accent marks of some dictionaries) is the missing part.

## Known gaps

* Stress for final-stressed words; word-final `ʔ`; `ai`/`au`/`iw` as diphthongs vs hiatus (`aising` ajsiŋ vs `kain`).
* e/i and o/u free variation (`pagkain` e or i) is read as written; Spanish loan phonology is by letter.
