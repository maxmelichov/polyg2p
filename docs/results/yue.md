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

| set | part | polyg2p | ToJyutping 3.2.0 | PyCantonese 5.0.0 | espeak-ng 1.52 |
|---|---|---|---|---|---|
| yue-g2p-benchmark, marked character | dev, 1,682 | 90.1% | 91.0% | 80.9% | 76.2% |
| | **test**, 446 | **89.0%** | 89.9% | 81.6% | 74.4% |
| CantoMap, syllables | dev, 102,060 | 92.0% | 89.2% | 88.8% | 88.6% (sample) |
| | **test**, 22,724 | **92.5%** | 89.9% | 89.4% | 88.9% (sample) |
| HKCanCor, syllables | dev, 93,885 (in-sample) | 96.2% | 92.7% | 91.2% | 84.2% (sample) |
| | **test**, 44,009 | **95.9%** | 92.4% | 90.7% | 84.7% (sample) |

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
* 2026-12-23: the examples of changed tones in 维基百科 香港粤语 (https://zh.wikipedia.org/zh-cn/香港粤语, section 变调: 樓 in 上樓, 錢 in 還錢, 會 in 開會, 鹿 in 長頸鹿, 璃 in 玻璃 ...):
  34 of 37 have the changed tone here. The others are 陳伯 and 何伯 (the surname before 伯 rises) and 填鴨 (aap2 there, aap3 here); not changed, the dictionary is built from other lists.

## 2026-12-23: faults of the text pass

A bare number of 7 to 11 digits is a cardinal unless a word for a telephone stands before it.

## 2026-12-25: frequent words

- 重 and 近 after an adverb of degree are cung5 and kan5 (好重, 好近); 啱 is ngaam1.

## 2026-12-31

會唔會 is wui5 m4 wui5, 咁樣 gam2 joeng2, 左邊 右邊 have bin1, 會見到 wui5; 下 after a verb is haa5 (睇下), 話 after 咩 at the end of a question waa2; ten words by hand, each backed by rime-cantonese, ToJyutping or the development labels. Chosen on the development parts,
which rise to 90.4% (yue-g2p-benchmark), 92.7% (CantoMap) and 96.5% (HKCanCor, in-sample). The tests were not scored again.

## 2027-01-01: words, short forms and loans

- *里* in names and as "mile" is lei5, "inside" leoi5 (2027-01-01).
