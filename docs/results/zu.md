# Zulu (`zu`)

Rules only (`src/zu.rs`), no lexicon or model. espeak-ng has no Zulu voice, so there is no espeak baseline. Symbols are
IPA (clicks `ǀ ǃ ǁ`, implosives `ɓ ɠ`, laterals `ɬ ɮ`, aspiration `ʰ`, breathy `ʱ`).

## What is not predicted

Zulu is tonal and the spelling does not write tone; none is predicted. Stress is written like the other
penultimate-stress languages here (`ˈ` on the vowel of the penultimate syllable); the vowel lengthening that goes with it
is not written. Numbers: `cardinal` reads 0 to 999,999,999 in the noun-class-neutral counting forms (`kunye kubili kuthathu`, `ishumi nanye`, `amashumi amabili`, `ikhulu`, `amakhulu`, `inkulungwane`, `izinkulungwane`, `isigidi`), larger ones digit by digit. Not checked against a native speaker; least certain: multipliers of 11 and more before `izinkulungwane`/`izigidi` (`ezingamashumi amabili`) and 0 as `iqanda`.

## Accuracy vs Wiktionary (WikiPron `zul_latn_broad.tsv`)

`tools/eval_acc.py zu --all --no-espeak` with `tools/collapse_zu.py` (shared with Xhosa): tone, length, phonation
diacritics, superscript prenasalisation and the velar/nasal that accompanies a click in the gold are dropped.

| set | polyg2p word acc | PER |
|---|---|---|
| whole gold (1 754 words, uniform) | 99.4% | 0.1% |

**In-sample.** The rules were written and adjusted while reading this same gold, so treat the figure as an upper bound; the
NCHLT words below are an independent reference. The ten misses are gold respellings (`inkwashu` without
`w`, `thwala` as `tala`, an initial `ʔ` on `oda`/`ayina`, `manje` with plain `n`) and `Botswana`.

## Rules

Clicks: `c q x` `ǀ ǃ ǁ`; `ch qh xh` aspirated; `gc gq gx` `ɡǀʱ…`; `nc nq nx` `ŋǀ…`; `ngc ngq ngx` `ŋɡǀʱ…`. `hl dl kl hh` ->
`ɬ ɮ kx h`. `b` is `ɓ` (plain `b` for `bh`, after `m`, except in the prefix `um-`: `umbala` `umɓala`). `ph th kh` aspirated.
`k` is `ɠ` word-initially and between vowels, `k` after `n`. `j` `dʒ`, `n` before `j`/`tsh` `ɲ`, `ng` `ŋɡ`, `nk` `ŋk`.
A nasal `m` before a non-labial consonant (`umdwebo`, `umzali`) is syllabic `m̩`.

Known limitation: the thousands multiplier and the added part are both joined with the same word, so 10 001 and 11 000 are read identically. The language has no separate standard spoken form that the module could use, so none is invented.

## 2026-12-22: NCHLT-inlang

The NCHLT-inlang pronunciation dictionary (SADiLaR, CC BY 3.0, 15,000 words; rule-made and checked by practitioners, so
evidence for letters, not for exceptions), `tools/africa_eval.py zu`, split by `sha256(word) % 5`. Folded: ejective and breathy
marks, `ɠ`/`k`, `ɦ`/`h`, `ɛ ɔ`/`e o`, the place of a nasal, the stop between a nasal and a fricative.

| set | before | after |
|---|---|---|
| dev, 11,916 words | 99.92%, PER 0.01% | 99.92%, PER 0.01% |
| test, 3,084 words, scored once | 99.90%, PER 0.01% | 99.90%, PER 0.01% |

`hh` is `ɦ` (`ihhashi`), was `h`. Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read; so are `Mnu. uMnu. Nks. Nkk. Dkt. njll.`.

## 2026-12-23: foreign names and acronyms

Zulu syllables are open, (N)C(w)V (Wikipedia "Zulu language", Phonotactics), so `c q x` before another consonant or at the end of a word are no
clicks: `Arctic` `ˈarktik`, `Iraq` `ˈirak`. In such names `ck` and a doubled consonant are one consonant (`Auckland`, `uMiller`), `y` with no vowel
behind it is `i` (`Gypsy`), and `k` before a consonant is `k`. A `k` that comes from `c` or `ck` joins no digraph
(`Clinton` `klˈinton`, `Auckland` `aˈukland`): loanwords have a plain `k` (same page, note 2). `cc` is `k`, `ks` before `e i y` (`Mecca` `mˈeka`). An acronym after a prefix is spelled: `i-NHK`, `iMS`, `Super-G`.

## 2026-12-23: sources in the language itself

A prefix joined to digits is one word: `angama-40` angamashumi amane, `ngele-11` ngeleshumi nanye, `we-1945` wenkulungwane ..., `ngu-30` ngamashumi amathathu; `R50` amarandi angamashumi amahlanu;
abbreviations `Mnz. Nksz. Slz. Dkt.` and others: Umkhandlu WesiZulu KaZwelonke, "Ukuvamisa imithetho yokubhala nobhalomagama lwesiZulu", 2021, rules 6.1 and 19; number forms from the Department of Basic
Education's isiZulu mathematics books, grades 2 and 3. The council writes Nks. for Nkosana; nkosazana is kept here. Dates (`ziyi-10 kuNhlolanja`) are not special. WikiPron development words unchanged (94.41%).

## 2026-12-23: faults of the text pass

A date with a prefix (`ka-15/03/2025`) has the name of the month. Capitals with a vowel are names and words (DAR ES SALAAM); letters are for those without one and for a short list of parties and unions (ANC, EFF, EAC).
