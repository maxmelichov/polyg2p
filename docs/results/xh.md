# Xhosa (`xh`)

Rules only (`src/xh.rs`), no lexicon or model; the same engine shape as Zulu ([zu.md](zu.md)). espeak-ng has no Xhosa voice,
so there is no espeak baseline.

## What is not predicted

Tone is not written and not predicted; vowel lengthening under penultimate stress is not written. Stress is `ˈ` on the
vowel of the penultimate syllable. Numbers: `cardinal` reads 0 to 999,999,999 in noun-class-neutral counting forms (`kunye`, `ishumi elinanye`, `amashumi amabini`, `ikhulu`, `iwaka`, `isigidi`), larger ones digit by digit. Uncertain, and the least sure of the five number tables: the stems of 5 to 9 as modifiers (`-thandathu`, `-xhenxe`, `-bhozo`, `-thoba`) and the linking `a-`/`eli-` + `na` before a unit after a ten or hundred (`amashumi amabini ananye`). Unit tests only.

## Accuracy vs Wiktionary (WikiPron `xho_latn_narrow.tsv`)

`tools/eval_acc.py xh --all --no-espeak` with `tools/collapse_xh.py`: tone, phonation diacritics (the narrow gold marks
voiceless `d̥ ɡ̊ b̥`, breathy and creaky vowels), length, superscript prenasalisation, the velar/nasal that accompanies a
click, and the superscript `ʷ` (we write a letter `w` after a consonant, so a `w` after a consonant is dropped on both
sides) are folded.

| set | polyg2p word acc | PER |
|---|---|---|
| whole gold (874 words, uniform) | 98.6% | 0.3% |

**In-sample**: the rules were fitted while reading this gold; the NCHLT words below are an independent reference. The misses
are gold variants (`inja` `indʒa`, `ipalamente` with `d`, `imhemhe`, `utyuthu` with `p`) and `ingxabela` where the gold has `ǃ`
for `x`.

## What differs from Zulu

`h` is `ɦ`; `rh` `x`, loan `r` stays `r`; `kr` `kx`; `tl` `tɬ`; `ty tyh dy` `c cʰ ɟ`; `dz`; `ngc nkc nc` all the nasal click
`ŋǀ`; `k` is always `k`; `nz mf mv` read as `ndz mpf mbv` except after the noun prefix `um-`; `ndl` is `ndɮ`; `nyh` `ɲ̥`;
`nj` `ɲdʒ`; `ng'` `ŋ`.

Known limitation: the thousands multiplier and the added part are both joined with the same word, so 10 001 and 11 000 are read identically. The language has no separate standard spoken form that the module could use, so none is invented.

## 2026-12-22: NCHLT-inlang

The same dictionary and scoring as for Zulu ([zu.md](zu.md)), `tools/africa_eval.py xh`.

| set | before | after |
|---|---|---|
| dev, 11,976 words | 94.65%, PER 0.60% | 99.16%, PER 0.09% |
| test, 3,024 words, scored once | 94.31%, PER 0.64% | 98.97%, PER 0.12% |

541 dev words gained, none lost: `tsh` is aspirated `tʃʰ` (`utshaba`) except after `n`, and a doubled vowel (`iibhodi`) is one long
vowel, not two syllables. WikiPron development words: 98.6% before, 98.7% after. Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are `Mnu. Nksz. Gq. Njing. njl.`.

## 2026-12-23: foreign names and acronyms

As in Zulu ([zu.md](zu.md)): `c q x` before another consonant or at the end of a word are no clicks (`Antarctic` `antˈarktik`), `ck` and a doubled
consonant are one consonant (`iSatellite`), `y` with no vowel behind it is `i`; a `k` from `c` is no part of `kr` (`Croatia` `kroatˈia`); `ty dy ny` before `w` stay palatal (`utywala`). An acronym after a prefix is
spelled: `yi-NSA`, `iMS`.

## 2026-12-23: sources in the language itself

Nine is `ithoba` (`alithoba`, `zilithoba`), not isithoba: Department of Basic Education, "Izibalo ngesiXhosa", grades 2 and 3; Unisa, Xhosa course, theme 3. A prefix joined to digits is one word
(`ama-6` amathandathu, `engama-60` engamashumi amathandathu), `R50` amarandi, km² izikwere zeekhilomitha (the Department's mathematics glossary). WikiPron development words unchanged (`tools/africa_eval.py`: 79.46%).

## 2026-12-23: faults of the text pass

A date with a prefix (`we-15/03/2025`) has the name of the month.
