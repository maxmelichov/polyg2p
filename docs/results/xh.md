# Xhosa (`xh`)

Rules only (`src/xh.rs`), no lexicon or model; the same engine shape as Zulu ([zu.md](zu.md)). espeak-ng has no Xhosa voice,
so there is no espeak baseline.

## What is not predicted

Tone is not written and not predicted; vowel lengthening under penultimate stress is not written. Stress is `ˈ` on the
vowel of the penultimate syllable. Numerals stay digits (no sourced agreement table).

## Accuracy vs Wiktionary (WikiPron `xho_latn_narrow.tsv`)

`tools/eval_acc.py xh --all --no-espeak` with `tools/collapse_xh.py`: tone, phonation diacritics (the narrow gold marks
voiceless `d̥ ɡ̊ b̥`, breathy and creaky vowels), length, superscript prenasalisation, the velar/nasal that accompanies a
click, and the superscript `ʷ` (we write a letter `w` after a consonant, so a `w` after a consonant is dropped on both
sides) are folded.

| set | polyg2p word acc | PER |
|---|---|---|
| whole gold (874 words, uniform) | 98.5% | 0.3% |

**In-sample**: the rules were fitted while reading this gold, the only Xhosa reference used; no held-out set. The misses
are gold variants (`inja` `indʒa`, `ipalamente` with `d`, `imhemhe`, `utyuthu` with `p`) and `ingxabela` where the gold has `ǃ`
for `x`.

## What differs from Zulu

`h` is `ɦ`; `rh` `x`, loan `r` stays `r`; `kr` `kx`; `tl` `tɬ`; `ty tyh dy` `c cʰ ɟ`; `dz`; `ngc nkc nc` all the nasal click
`ŋǀ`; `k` is always `k`; `nz mf mv` read as `ndz mpf mbv` except after the noun prefix `um-`; `ndl` is `ndɮ`; `nyh` `ɲ̥`;
`nj` `ɲdʒ`; `ng'` `ŋ`.
