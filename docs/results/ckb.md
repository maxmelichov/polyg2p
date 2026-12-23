# Sorani Kurdish (`ckb`)

Rule file `data/rules/ckb.rules`: Kurdish Arabic alphabet. The only vowel the script leaves out, the short i (bizroke, `ə` here), is
put where the consonants need it (`[post]`: sonority of the coda, no initial clusters but `Cw Cj`, the subjunctive `بـ` in compound
verbs). `و`, `ی` are vowel or glide by their neighbours; initial `ر` is the trill. Numbers, symbols, Arabic digits. An ending
typed on digits is part of the number word (`5ی` peːnʤiː, `2008دا`); the endings are listed in the rule file (S. Ahmadi, *A Formal
Description of Sorani Kurdish Morphology*, 2021), any other word typed on digits stays a word (`5دۆلار`). The ordinal is `-am`, after
a vowel `-ham` (`18ەم` haʒdaham; Omniglot, "Numbers in Kurdish (Soranî)").
Sources: Thackston *Sorani Kurdish*, McCarus 2009, Mahmudi & Veisi 2020 (syllable structure).

| gold, words sha256 % 5 | n | word acc | PER |
|---|---|---|---|
| WikiPron `ckb_arab_broad` dev, notation only | 774 | 67.3% | 9.6% |
| ... with `tools/collapse_ckb.py` | 774 | 82.9% | 4.1% |
| WikiPron test (2026-12-22, one look), notation only | 198 | 66.2% | 9.8% |
| ... with the fold | 198 | **84.8%** | 3.9% |
| AsoSoft Kurdish-G2P words dev, notation only | 6 939 | 90.5% | 1.3% |
| ... with the fold | 6 939 | 95.0% | 0.7% |
| AsoSoft test (2026-12-22, one look), notation only | 1 646 | 91.1% | 1.3% |
| ... with the fold | 1 646 | **94.4%** | 0.8% |

The WikiPron gold mixes narrow and broad transcribers (`ɾ`/`r`, vowel qualities, initial clusters with and without `ə`). The AsoSoft set
(github.com/AsoSoft/Kurdish-G2P-dataset, frequent words by hand, transliteration mapped to IPA; no licence file: evaluation only)
is the better test. espeak-ng has no Sorani voice.

Known gaps: the short vowel in long clusters across a stem and its endings (نووسنەوە), stress is by rule and unmeasured.
