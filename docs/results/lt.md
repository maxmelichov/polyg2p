# Lithuanian (`lt`)

Rules (`src/lt.rs`), a character-level stress tagger (`data/lt-stress.g2p`, 0.6 MB) and a list of words (`data/lt-stress.lex`): 5 495
that the tagger gets wrong, and 35 973 frequent ones, only so that the tagger need not be asked. All come from two CC BY 4.0 sources
(NOTICE): a pronunciation lexicon made from LIEPA-3 and EMO, and the LT Stressed Corpus (MATAS, ALKSNIS). `tools/lt_stress_data.py` and
`tools/train_stress.py` rebuild them.

## Accuracy

Every set was split before anything was read: accented lists by sha256 of the lemma, WikiPron by sha256 of the word, bucket 0 of 5 is
test. Rules and tables were written against dev only; test was scored once, on 2026-12-22, with the final build. Before this change the
language was not implemented. Scripts: `tools/eval_stress.py`, `tools/eval_acc.py`.

| set | split, n | polyg2p | espeak-ng |
|---|---|---|---|
| stress, accented Wiktionary forms | dev, 91 639 | 90.4% | 34.8% |
| the same, weighted by word frequency | dev | 96.0% | 57.0% |
| whole word, segments and stress, on the forms WikiPron has | dev, 9 369 | 86.7% | 10.1% |
| segments only, WikiPron: word accuracy (PER) | dev, 12 175 | 92.8% (0.7%) | 24.8% (16.5%) |
| stress in sentences, curated set | dev | 81/86 (94.2%) | 64/86 (74.4%) |
| stress in sentences, hard tokens | dev | 37/40 (92.5%) | 20/40 (50.0%) |
| stress in sentences, homograph pairs | dev | 37/66 (56.1%) | 33/66 (50.0%) |
| stress, accented Wiktionary forms | test, 24 191 | 91.5% | 34.9% |
| the same, weighted by word frequency | test | 97.5% | 60.0% |
| whole word, segments and stress, on the forms WikiPron has | test, 2 895 | 90.1% | 9.6% |
| segments only, WikiPron: word accuracy (PER) | test, 3 121 | 92.9% (0.8%) | 24.4% (16.7%) |
| stress in sentences, curated set | test | 69/70 (98.6%) | 49/70 (70.0%) |
| stress in sentences, hard tokens | test | 7/8 (87.5%) | 6/8 (75.0%) |
| stress in sentences, homograph pairs | test | 10/18 (55.6%) | 9/18 (50.0%) |

**The WikiPron test rows are not clean**: the segment rules started from an earlier draft of this language that was tuned on 90% of the same
WikiPron file under another split.

**Words the model has never seen**: the tagger alone, without the list, puts the stress on the right syllable in 92.5% of
11 557 held-out dev words and 92.8% of 22 932 held-out test words (split by sha256 of the word, so other forms of the same lemma can
be in training). The accented Wiktionary forms are an independent list, but many of them are also in the training sources.

The accented list gives the stress of the inflected forms it has, and many spellings have two (`gerai` adverb / dative, `labai`): some
counted errors are the other reading. In sentences the engine always takes one reading, so homograph pairs are at chance.
`tools/collapse_lt.py` drops length and vowel quality and merges spelling variants of the gold (`tʲʃʲ`/`tʃʲ`, `aj`/`ai`, `ʲje`/`ʲie`).
WikiPron `lit_latn_narrow` and the accented forms are CC BY-SA, used for scoring only; the sentence sets are the MIT-licensed Kirtis
benchmark files.

## Notation

`a aː ɛ ɛː eː ɪ iː ʊ uː oː ɔ`, `ai au ei ɛu ui ie uo`, `v`, `ʲ`, `ɣ x`. A stressed `a e` that lengthens is `aː ɛː`. The pitch accent is not written.

## Known limits

- Homographs by stress (`namo`, `šakos`, `dienos`) are not disambiguated.
- The numerals 1 and 2 before a unit are masculine, so feminine units are not in the table.

## 2026-12-23

*ck* of names is `k` at the end of a word and before a consonant (*Blacks, Rock*); *Trockis* keeps `tsk`. An acronym with an ending is spelled out (*NSA-us*).

## Numerals of rulers and centuries

`Vilhelmas II` is antrasis, `II pasaulinis karas` antrasis, `III dalis` trečioji, `II skyrius` antras (`src/rulers.rs`). Sources: Roman numerals give the order and
take no ending (III dalis is 3-ioji dalis), the municipal number memo at https://www.visaginas.lt/lt/doclib/maqe8mmljnesj7zxty1vh7qmpb53rxfz; lt.wikipedia.org "Antrasis
pasaulinis karas". The definite form after a ruler's name follows that of the war; no source opened states it for names.

## 2026-12-23: faults of the text pass

1 and 2 agree with the noun (dvi knygos) by `data/num_gender.tsv`.

## 2026-12-25: frequent words that were read wrong

- Stress of frequent words that the model misses (`šiandien`, `galiu`, `panašiai`; list in `src/lt.rs`). `JAV` is read by letter.

## 2027-01-01: words, short forms and loans

- *i* of international words with j after it, *ie-* with j, *š* before *s*, stress of comparatives.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (12,180; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 92.8% | 98.3% |
| now | 93.4% | 98.5% |
