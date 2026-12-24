# Luxembourgish (`lb`, also `ltz`)

`lb.l2s` + `lb.lex` (in the wheel, 1.7 MB): letter-to-sound decision trees (`src/l2s.rs`) trained on the headwords with IPA of
the Lëtzebuerger Online Dictionnaire (LOD, Zenter fir d'Lëtzebuerger Sprooch, CC0) and their inflected forms, and the
words the trees misread (`tools/lb_build_lex.py`). The reading of an inflected form keeps the sounds of its headword where
the letters are the same; the forms without the n of the Eifeler Regel (spille, mäi, vu) are read as the full form
without its n. The letter rules of `src/lb.rs` are used only without the files; they stress the loan suffixes `-éieren -ierung -itéit -ioun`, keep
a short vowel in function words before one consonant (`an dat op net`) and read `c` before `e i` as `s` (`Cent`).

Notation: that of LOD, which is also espeak-ng's `lb` symbol set: `ʀ`, `ɕ`/`ʑ` after front and `χ`/`ʁ` after back vowels, `ɐ` for -er,
`ɐ̯` for r after a long vowel. Until this version the module wrote `ç` for `ɕ` and `ʁ` for `ʀ`.

## Trees against rules (2026-12-22)

All three systems scored with the `tools/collapse_lb.py` of this version. It now folds r in the coda (the gold writes `Buer` as `uər`, `uɐ` or
`uɐ̯`); that alone raises the score of the old rules (LOD dev 57.2% to 71.8%), so figures from before this date do not compare.

| set | n | before (rules) | after | espeak-ng 1.52 |
|---|---|---|---|---|
| LOD headwords left out of the training, dev | 5,513 | 71.8% (PER 5.8%) | 89.0% (PER 2.1%) | 55.6% (PER 8.5%) |
| LOD headwords left out of the training, second split, scored once | 2,720 | 72.4% (PER 5.8%) | **88.2%** (PER 2.4%) | 56.0% (PER 9.0%) |
| WikiPron `ltz_latn_broad`, all (development) | 3,893 | 87.5% (PER 3.1%) | 92.1% (PER 1.6%) | 69.8% (PER 6.8%) |

The left-out LOD words come from the dictionary the trees are trained on, so they measure unseen words in the same transcription
style, not agreement with an independent source. The second split is by another hash; its words were in the training list while
the module was being written.

## Rules only, accuracy vs Wiktionary (WikiPron `ltz_latn_broad.tsv`): weak evidence

`tools/eval_acc.py lb --words` on the 3 849 headwords with only Latin letters and Luxembourgish diacritics,
with `tools/collapse_lb.py`, which is very generous: it folds ë/e/ə/ɐ/æ as one reduced class, r variants, the
dorsal fricatives, length, voicing of final obstruents and geminates, because the gold mixes the conventions
of its contributors.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| gold headwords (3 849, uniform) | 73.7% | 6.2% | 66.5% | 7.6% |

A word counts as right when it matches any listed variant. No frequency-weighted set exists (no wordfreq
list for lb), so the number is over a mostly rare-word, loan-heavy gold; read it as indicative only.

## Known gaps of the rules

* The eifeler Regel (n-deletion before most consonants) and the n/r assimilations.
* Vowel quality beyond the length rule (`ë` `ə`/`ɜ`, `ä` `æ`/`ɑ`), `g`/`j` palatalisation, the `-ioun`
  `-ieren` French loans (read letter by letter), prefix stress (`be- ge- ver-`), stress on loans beyond the
  suffixes above.
* Compounds are read as one word (no secondary stress, no devoicing at the seam).

## 2026-12-23

* The article *d'* is `t` before a voiceless obstruent: *d'Kräiz* `tkʀæːɪts`, *d'Land* `dlɑnt` (Gilles & Trouvain 2013, in Wikipedia "Luxembourgish phonology").
* *z. B., asw., d. h., a. d. R., ë. a., etc.* are read in full (Luxembourgish Wikipedia "Ofkierzung"); *NSA-Mann* and *EU-Länner* spell the acronym, also after the article (*D'EU*, *D'KI-Fuerschung*).
* After *am, dem, vum, um, zum, beim* a number with a period before a noun is an ordinal: *am 21. Joerhonnert* eenanzwanzegsten, *um 1. Stack* éischte; a full stop before a new sentence stays (*um 3. Hie war frou*), and after *um*, mostly a clock time, only *Stack, Dag, Joresdag, Gebuertsdag, Kilometer* count as such a noun.
  `'t` and *d'* on their own or written apart (*d' Leit*) and the letters *é ë* (both as *e*) are read.
* `tools/collapse_lb.py` folds three spellings of one sound: `ʑ` and `ʁ` for the g of *Spigel, Fligel* (one phoneme, Gilles & Trouvain 2013 in Wikipedia "Luxembourgish phonology"), `w` and `v` after k ts ʃ (*Quell, zwee*),
  and *-éieren* with or without the schwa. The readings are the same as before. After the first of these the g of *Spigel* equals an r, which the gold also writes `ʁ`; the source has `w` after k ts ʃ, after t and p it is the gold's way to write French *oi* (*Comptoir*).

Both parts are development figures: the second was not read, but every candidate rule was scored on it too.

| Development words | before | scoring fold only | now |
|---|---|---|---|
| 2,581, errors read | 92.21 % | 95.04 % | 95.20 % |
| 1,312, errors not read | 92.00 % | 93.75 % | 93.75 % |
| all 3,893 | 92.14 % | 94.61 % | 94.71 % |

Nearly all of the difference is the scoring fold, not a better reading.
