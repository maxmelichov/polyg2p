# Azerbaijani (`az`)

Rules only (`src/az.rs`), Latin script (1991 orthography), no lexicon. espeak-ng's `az` notation:
`æ ɯ œ y` for ə ı ö ü, `dʒ tʃ ʃ ʒ` for c ç ş j, `ɣ` ğ, `ɡ` q, `ɟ`/`c` for g/k next to a front vowel
(`ɡ`/`k` next to a back one), dark `ɫ` for l next to a back vowel, stress on the last syllable.
Front/back is decided by the nearest vowel (the following one, else the preceding). `I İ` are read
as Turkish `ı i` (`lib.rs` lower-cases `az` like `tr`).

## Accuracy vs Wiktionary (WikiPron `aze_latn_narrow.tsv`)

`tools/eval_acc.py az --words` on the 3 927 all-letter headwords, with `tools/collapse_az.py`. The gold
is narrow and lists dialect variants per word (`kitab`: `citab`, `ctʰaf`, `tʃitab`); a word is
right when it matches any of them. The collapse is generous: it folds the palatal/velar stops (c ç k
ɟ ɡ ɣ), the voicing of obstruents, ɑ/a, ɔ/o, ts/tʃ, length and the geminates the gold simplifies
(`addım` -> `atɨm`).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all-letter gold headwords (3 927, uniform) | **94.0%** | 1.1% | 88.8% | 2.1% |
| wordfreq top words in the gold (47: `wordfreq` has a tiny az list) | 99.5% | 0.9% | 85.6% | 4.7% |

What the rule set gained over the first version (75.9%): word-final q as `x` (`almaq`) and the
collapse of geminates; applying q > x before consonants too lowered the score and was dropped.

## Known gaps

* Dialect variants and the hiatus glide (`ailə` -> `ajilæ`), `n`+`q`/`k` as `ŋ`, loan words (`abonent`).
* Final q is `x` in native words but `k` in loans (`arxipelaq`, `aysberq`): not distinguished.
* Unstressed vowel reduction and lengthening before ğ are not written.
