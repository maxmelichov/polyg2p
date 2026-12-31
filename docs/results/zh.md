# Mandarin Chinese (`zh`, `zh-tw`)

Standard Putonghua (`zh`; also `cmn`, `zh-cn`, `zh-hans`, `zh-hant`) and the readings of Taiwan (`zh-tw`), from simplified or
traditional characters. `src/zh_text.rs` (written text), `src/zh.rs` (words, readings, sandhi, IPA), lexicon `zh.lex`
(2.1 MB, in the wheel, `tools/build_zh.py`). There are no rules for a language without its lexicon: without `zh.lex` the CLI
exits 2 and Python raises (`G2p::missing_data`).

## Steps

1. Written text: full-width forms, cardinals (两 / 二), ordinals, years, dates, clock times, phone and identity numbers digit by
   digit (1 as 幺), decimals, percent, fractions, ranges, scores, money, temperatures and units.
2. Words: unigram Viterbi over 126,742 words with the counts of jieba; a number is one word. Traditional characters are looked
   up as simplified ones, but a traditional form with fewer readings keeps its own (隻 zhi1, 乾 gan1 / qian2), and in traditional
   text 只 is never 隻.
3. Readings: the word's reading, else the usual reading of each character. 13 characters that stand alone as words
   (为 得 地 长 了 着 薄 只 还 中 倒 待 供) are read by a logistic regression over the neighbouring words (`packs/zh-ctx.tsv`, 15 kB,
   `tools/train_zh_ctx.py`); these are the characters where it beat the dictionary on the development sets.
   `zh-poly.g2p`, the neural polyphone pack of docs/polyphones.md, is not used here.
4. Tones: third-tone sandhi by feet built from the word structure (小 / 老虎 21 35 21, 展览馆 35 35 21), 一 and 不, the neutral tone
   (word list `packs/zh-neutral.txt`, suffixes, V一V), erhua.
5. Latin words go to the English engine. `zh-tw`: 448 character readings and 1,524 words of McBopomofo that differ (期 qi2, 垃圾 le4 se4),
   俄 e4; the neutral tone of the mainland word list is not applied (學生 sheng1), and 1 in a telephone number is yi1, not yao1.

## Notation

* Tones are Chao letters after the syllable, as for Punjabi: `˥`, `˧˥`, `˨˩` (`˨˩˦` before a pause), `˥˩`. A neutral tone is one
  letter by the tone before it: `˨` after the first, `˧` after the second, `˦` after the third, `˩` after the fourth, as in the
  WikiPron gold. The digits of espeak-ng's `cmn` are not used: espeak-ng 1.52 writes the first and the fourth tone both as `5`
  in its IPA (妈 and 骂 are `mˈɑ5`), so its IPA cannot be told apart by tone.
* zh ch sh r `ʈʂ ʈʂʰ ʂ ʐ`, j q x `tɕ tɕʰ ɕ`, z c s `ts tsʰ s`, h `x`; the vowel of zi `ɹ̩`, of zhi `ɻ̩`; erhua ends in `ɻ`; glides
  `j w ɥ`. No stress marks. Words are separated by a space.

## Accuracy (2026-12-22)

Syllable accuracy on sentences with pinyin written by people. "Neutral" counts a full tone for a neutral one and the
other way as right, because the label sets disagree on it (个: BZNSYP ge5 325, ge4 250; AISHELL-3 nearly always ge4). Tatoeba is
scored on dictionary tones (`--lexical`), the others on spoken ones. "Before" there was no `zh`: the code was refused.

| set | part | polyg2p | neutral tolerated | whole sentences | pypinyin 0.56.0 | espeak-ng 1.52 (sample) |
|---|---|---|---|---|---|---|
| AISHELL-3, read speech | dev, 578,804 syllables | 95.98% | 96.84% | 67.2% | 93.36% / 94.09% | 93.63% / 95.36% |
| | **test**, 141,454 | **95.84%** | 96.71% | 66.3% | 93.35% / 94.08% | 93.11% / 94.90% |
| BZNSYP, read speech | dev, 130,616 | 97.34% | 98.81% | 66.8% | 92.55% / 94.49% | 83.69% / 85.62% |
| | **test**, 32,461 | **97.26%** | 98.76% | 66.5% | 92.42% / 94.53% | 83.46% / 85.50% |
| Tatoeba, reviewed pinyin | dev, 97,270 | 97.92% | 99.37% | 82.7% | 94.45% / 97.99% | 89.14% / 91.39% |
| | **test**, 25,291 | **97.84%** | 99.34% | 82.3% | 94.29% / 98.02% | 88.60% / 90.93% |
| CPP, one polyphone per sentence | dev, 89,010 | 93.22% | 94.27% | | 88.07% / 88.68% | 70.8% / 72.4% |
| | **test**, 10,254 | **93.14%** | 94.14% | | 88.12% / 88.72% | 71.7% / 73.0% |

The pypinyin and espeak columns give the strict and the neutral-tolerant score.

* espeak-ng was read through its `-x` mnemonics, turned back into pinyin, so its notation costs it nothing; it is scored on a
  sample of 1,500 sentences spread over the set. A sentence where its syllable count differs (it reads some erhua words with the
  English voice) counts as wrong, which is most of its loss on BZNSYP. On Tatoeba its tone sandhi counts against it.
* WikiPron `cmn_hani_standard_broad` (development score, `tools/collapse_zh.py`): 98.7% of the running words of wordfreq's list
  (31,038 words), 94.9% of all 147,289 words, PER 1.0%. Without tones: 97.6% against 61.0% for espeak-ng's IPA.
  Many of the errors are readings that Wiktionary lists for the traditional sense of a simplified character only (万 mo4, 广 yan3).
* Written text: 90.8% of 229 dev and 89.1% of 55 test of the cases of PaddleSpeech and WeTextProcessing (Apache-2.0) come out as expected.
* Running text: 89,484 Tatoeba sentences give no empty line, no dropped character, no unread digit and no unknown symbol.

Splits: every set was cut by sha256(sentence) % 5 before any error was read; bucket 0 is the test part, scored once. AISHELL-3
(Apache-2.0): only the official training transcripts were used; the test part is of the same corpus as the counts and weights in
`zh.lex`, so it is an in-domain score, and rows of `zh_aishell3_*` (`tests/locked`) may be among the training sentences: those locked
sets are not clean for this engine. BZNSYP (non-commercial licence) and CPP (Wikipedia text) are for evaluation only and in no
file. CPP: its training and dev files are "dev", its test file is the test. Published there: g2pM 97.3%, g2pW 99.1%, both trained on
the training file; this engine is not. Neither was run here.

## Known gaps

* CPP keeps one target per sentence, mostly rare readings: 阇 艮 镐 攒 塞 卷 铣 覃 陂 迤 (names and Buddhist terms) carry most of the loss.
* 塞 in unknown foreign names is read sai1; 个, 过 and the locative 上 里 keep a full tone where many speakers have a neutral one.
* `985`, `930` and other codes without a cue are read as cardinals; `1-2` between two teams is a range unless a score word is near.
* The Taiwan readings come from one input-method lexicon and were not measured against a Taiwan gold.

## 2026-12-23: faults of the text pass

〇 is 零; 说服 is shuōfú (shuìfú in zh-tw); a bare number of 7 to 11 digits is a cardinal unless a word for a telephone, a mobile or an identity number stands before it. So does a number after QQ群 or 微信.

## 2026-12-25: frequent words

- `zh-tw`: a reading of the Taiwan table whose sounds, not only tones, differ from the mainland one counts only from a short list in `tools/build_zh.py`; the table puts rare readings first (大家 was da4 gu1, 怎麼 ze3 mo5).
- 地 after a doubled word or 然 is the adverb mark (慢慢地); 曾 before a title is the surname Zeng.

## 2026-12-31: words

264 word readings in `packs/zh-words.tsv`: 血 in compounds is xue4 (血管, 缺血), 尽快 jin3, 差劲 cha4, 装载 zai4. Alone, 脏 is zang1, 哄 hong3, 妳 ni3; 觉 after 睡 is jiao4 (睡了个好觉).
367 readings were proposed from a comparison with pypinyin and each was then checked automatically. A reading stays when at least half of the sources that have the word give it; the sources are
CC-CEDICT (CC BY-SA) and the dictionary of the Ministry of Education of Taiwan (CC BY-ND, g0v/moedict-data), both used as a check only with nothing copied from them, phrase-pinyin-data (MIT), Unihan and the development labels of
AISHELL-3, BZNSYP and Tatoeba. 236 are listed as such, 24 contain a listed word that has the syllable in question, and for 4 it is the only reading of the character in Unihan (`kTGHZ2013`). 103 were taken out: 57 in no source, 40 with another
reading in all of them, 6 outvoted.

`zh-tw`: words whose mainland reading changed keep the reading of Taiwan where the ministry's dictionary has it (`TAIWAN_HAND` in `tools/build_zh.py`: 光栅 zha4, 抹布 mo3, 巷道 xiang4).
`tools/build_zh.py` now writes the whole of `zh.lex`; the words of `[tw]` came from a separate script before.
Development scores: AISHELL-3 95.98% to 95.99%, BZNSYP 97.34% to 97.39%, Tatoeba 97.94% to 97.98%, WikiPron 94.9% to 95.0%. The tests were not scored again.
