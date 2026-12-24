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

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Albanian entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_sq.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (4,917 words, stress on 3,822) | before | 86.7% | 72.5% |
| dev (4,917 words, stress on 3,822) | after | 86.7% | 90.8% |
| dev (4,917 words, stress on 3,822) | espeak-ng | 72.2% | 76.4% |
| test (1,273 words, stress on 1,027) | before | 87.6% | 73.0% |
| test (1,273 words, stress on 1,027) | after | 87.6% | 89.7% |
| test (1,273 words, stress on 1,027) | espeak-ng | 71.6% | 76.1% |

The stress rule is new: the last syllable of the stem, with the inflectional endings unstressed and short word lists for the exceptions
(before: a placement read off espeak's output). What remains is lexical stress of loans and place names.

## Numerals of rulers and centuries

`Viktor Emanueli III` is i tretë, `Lufta II Botërore` e dytë, `shekullin XIX` e nëntëmbëdhjetë, `i 20-të` i njëzetë; ordinals up to 20 (`src/rulers.rs`). Sources:
sq.wikipedia.org "Lufta e Dytë Botërore", "Gjuha shqipe" (shekullin e 19-të, shekullit të njëzetë). No source opened states the rule for names.

## 2026-12-23: faults of the text pass

dmth, tel.; a Roman numeral after any capitalised name and after kapitulli; xhamí; an ending after an acronym (OKB-së).
