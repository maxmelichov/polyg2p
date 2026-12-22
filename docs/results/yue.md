# Cantonese (`yue`)

Hong Kong Cantonese (`yue`; also `zh-hk`, `zh-yue`), from traditional or simplified characters. `src/yue.rs` on the words, look-up and
written-text pass of `src/zh.rs` and `src/zh_text.rs`; lexicon `yue.lex` (3.4 MB, in the wheel, `tools/build_yue.py`): 29,168 characters,
202,089 words, 26,168 with a reading of their own, among them the changed tones (電話 din6 waa2). Without the file the
CLI exits 2 and Python raises.

呢 before a measure word is ni1 "this", elsewhere the particle ne1; 到 is dou2 after a verb of getting or perceiving (搵到), else
dou3. `data/yue-poly.g2p` (docs/polyphones.md) is not used: on the development sets it changed one-character words by +0.1 to
+0.3 points and made words worse.

## Notation

Jyutping onsets and rimes in IPA: `p pʰ t tʰ k kʰ kʷ kʷʰ ts tsʰ`, long vowels with `ː` (`aː ɛː iː ɔː uː œː yː`), short `ɐ e ɪ o ʊ ɵ`,
final stops plain `p t k` (always unreleased), syllabic `m̩ ŋ̩`. Tones 1 to 6 are `˥ ˧˥ ˧ ˨˩ ˩˧ ˨` after the syllable; checked syllables use
the same letters (1 3 6). espeak-ng's `yue` writes Jyutping letters with digits instead of IPA (香港 `hˈoenɡ1 ɡˈonɡ2`), so it is not followed.

## Accuracy (2026-12-22)

@@TABLE@@

* yue-g2p-benchmark (hon9kon9ize; no licence file, evaluation only): one marked character per sentence from words.hk, a spoken and a
  classical text. CantoMap (GPL-3.0, evaluation only): spoken Hong Kong Cantonese as pronounced, with contractions and lazy
  sounds (le1 for ne1). HKCanCor (CC BY 4.0): its dev files gave reading counts to `yue.lex`, so "dev" there is in-sample; the test
  files were held out. Splits by sha256 of the sentence or file name % 5.
* espeak-ng through its `-x` output, a sample of 1,500 utterances for the two corpora.
* WikiPron `yue_hani_standard_broad`, all 106,231 words (development score, `tools/collapse_yue.py`): 92.4%, PER 1.2%; espeak-ng 78.8%,
  PER 6.1%.
* Running text: 20,854 Tatoeba sentences, nothing dropped or left unread.

## Known gaps

* Changed tones outside the word list (條 tiu2, 位 wai2, 園 jyun2 as nouns), literary against spoken readings of single characters
  (行 hang4 / haang4, 重 cung5 / zung6), sentence particles whose tone carries the mood.
* ToJyutping is better on the benchmark's spoken part (the table); not analysed further.
