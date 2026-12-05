# Albanian (`sq`)

Rules only (`src/sq.rs`), Latin script, no lexicon. Digraphs `dh gj ll nj rr sh th xh zh`; `ë` schwa
(`ʌ` when it carries the primary stress, as espeak); `ç` `tʃ`, `c` `ts`, `x` `dz`, `q` `tɕ` and `gj` `dʑ`
(espeak's symbols for the palatals, the Wiktionary data has `c ɟ`). `r` is the flap `ɾ` and `rr` the
trill `r`: espeak writes `r` for both, the flap is kept apart here.

## Accuracy vs Wiktionary (WikiPron `sqi_latn_broad.tsv`)

`tools/eval_acc.py sq` with `tools/collapse_sq.py` (folds ɛ/e, ɔ/o, a/ɑ/ä, the palatals c ɟ tɕ dʑ kʲ,
r/ɾ, ʌ ə, length and stress).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (206, frequency-weighted; `wordfreq` has a short list) | **99.1%** | 1.3% | 93.3% | 3.1% |
| all lower-case Latin-letter gold headwords (4 625, uniform) | **91.0%** | 2.0% | 75.6% | 4.7% |

The uniform set is rare words and compounds; most of the remaining mismatches are a final `ë` the
gold drops (`armë` -> `arm`; 798 of 1 089 final-ë headwords keep it, so the rule keeps it) and
gold gemination (`barqe` -> `barcce`). Making `n` before `k g` a `ŋ` was tried and lowered accuracy
(91.0% -> 89.2%), so it is not applied.

Stress is a statistical placement taken from espeak's output on 12 000 headwords (see the module
docs): penultimate for vowel-final and `ë`-final words, final syllable for 32 consonant endings
(`-ll -em -an -ak -or -sh ...`), penultimate for the rest. Albanian stress is lexical and many words
break this; the gold has no stress marks to check it against, so stress is unmeasured.

## Known gaps

* Lexical stress exceptions; the `ɛ`/`e` and `a`/`ɑ` allophones espeak writes.
* Gheg dialect forms and the gold's final-ë deletions.
