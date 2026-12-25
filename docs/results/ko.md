# Korean (`ko`)

Rules (`src/ko.rs`) and two compiled-in lists: `data/ko_compounds.txt` (compounds with a tensed onset or an
inserted ㄴ) and `data/ko_sino.txt` (Sino-Korean syllable pairs tensed after ㄹ, from libhangul's Hanja list).
Hangul syllables are decomposed into initial, vowel and final jamo and the sound changes of the Standard
Pronunciation Rules are applied to the syllables of the whole phrase, so they also cross word boundaries
(`밥 먹는다` pɐm mʌŋnɯndɐ, `할 일` hɐɫ ɫiɫ, `못 잊어` mon nidʑʌ). A text pass writes digits out in Hangul first:
native numerals before native counters (`3개` 세개, `20살` 스무살, `3시` 세시), Sino-Korean elsewhere, dates
(`6월` 유월), clock times, phone numbers, fractions, ranges, units and currencies; capital-letter acronyms are read by
their Korean letter names (`KBS` 케이비에스). Hanja are read with their Sino-Korean sound (`data/ko_hanja.txt`: `大韓民國` 대한민국); jamo-only strings (`ㅋㅋㅋ`) are not read. Numbers separated by spaces stay
apart (`100 205` is two numbers; Korean groups thousands with a comma).

## Accuracy vs Wiktionary (WikiPron `kor_hang_narrow.tsv`)

`tools/eval_acc.py ko` with `tools/collapse_ko.py`. The collapse keeps the lenis / tense /
aspirated contrast of the stops, the vowel and the finals, and folds what is allophonic or a
transcription habit: voicing of the lenis stops, unreleased marks, vowel length, the ㅐ/ㅔ merger,
the glottal/palatal/labial allophones of ㅎ (`ɦ ç ɸ x`), `ɲ ʎ` vs `nj lj`, and a glide after
ㄴ ㄹ ㅎ ㅋ ㅈ ㅊ ㅅ.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (11 666, frequency-weighted, `wordfreq[cjk]`) | **99.3%** | 0.4% | 88.2% | 9.6% |
| every headword of the gold (`--all`, 30 421, uniform) | **96.0%** | 0.6% | 59.1% | 9.9% |

2026-12-22; before that date 98.5% and 95.1%. The gold is
Wiktionary's narrow transcription, which already applies Wiktionary's own sound-change module, so the
agreement shows that the rules reproduce that module, not that they match a speaker.

espeak applies none of the sound changes (`국물` ɡˈuqmuɫ, `같이` ɡˈɐtɕhi, `학교` hˈɐqk-jo) and
writes tense stops as `q`, `t-`, `p-`; its large gap on the uniform list is mostly that.

## Accuracy vs dictionary pronunciations (2026-12-22)

`tools/ko_pron_eval.py GOLD`: pronunciations written in Hangul, spelled out letter by letter. Sources: the learner's
dictionary (한국어기초사전, headwords and conjugated forms) and the Standard Dictionary (표준국어대사전, headwords) of
the National Institute of Korean Language, CC BY-SA 2.0 KR, evaluation only; and the worked examples of the Standard
Pronunciation Rules as collected in g2pK (Apache-2.0). Dictionary items were split by sha256(item) % 5 before any
error was read: bucket 0 is the test part, scored once.

| set | n | before | after | espeak |
|---|---|---|---|---|
| rule examples, words and phrases (development) | 371 | 62.0% | **95.7%** | 22.9% |
| learner's dictionary headwords, dev | 33 773 | 93.5% | **99.8%** | 57.5% |
| learner's dictionary conjugated forms, dev | 25 426 | 94.0% | **99.3%** | 34.2% |
| Standard Dictionary headwords (mostly rare), dev | 174 393 | 92.0% | **96.4%** | 51.5% |
| learner's dictionary headwords, **test** | 8 526 | 93.4% | **98.7%** | 58.4% |
| learner's dictionary conjugated forms, **test** | 6 295 | 94.3% | **99.2%** | 34.9% |
| Standard Dictionary headwords, **test** | 43 605 | 92.0% | **96.1%** | 51.5% |

The learner's headwords score 99.8% on dev and 98.7% on test: the compound list was extended while reading development
errors, so the test figure is the one to quote.
Part of the remaining headword errors are typing errors of the dictionaries (`학쑬지` for 학술지 next to 학쑬찌, `놀고먹슴니다`).

## Notation

espeak's inventory: `ɐ ʌ ɯ ɛ e o u i`, `ɕ`, `dʑ`, onset `ɾ` / final `ɫ`, aspirates as stop + `h`
(`kh th ph tɕh`), `ɡ d b dʑ` between voiced sounds, `ˈ` before the vowel. Departures, on purpose:

* tense stops are `k͈ t͈ p͈ s͈ tɕ͈` (espeak's `q`, `t-`, `p-` are not systematic: `q` is also a final ㄱ);
* word-initial lenis stops are voiceless (`k t p tɕ`, as WikiPron), espeak voices ㄱ ㄷ there;
* the sound changes are made (see above); ㄹ+ㄹ is `ɫɫ`;
* stress is espeak's placement (Korean has none): `ˈ` on the first syllable with a written final
  (else the first), `ˌ` on every second syllable after it.

## Known gaps

* Tensification and ㄴ-insertion in compounds are lexical. Outside the lists a few second members are handled by rule
  (`-성 -권 -법 -증 -점`, `길 거리 소리 집`, `역 용 염 잎`); rare compounds of the Standard Dictionary are the largest
  remaining group (`적성병`, `잣엿`).
* Homographs are not told apart: 잠자리 (bed 잠짜리 / dragonfly 잠자리), 고가, 인적.
* English ordinals in Korean text (`3rd`, `21st`) are read in English; `세 번째` is as common a reading, and no norm was found.
* Numerals before a counter follow 표준 발음법의 이해 of the National Institute of Korean Language (https://korean.go.kr/nkview/nknews/200408/73_5.html, 2026-12-23): 열 and 여덟 tense
  the counter (`열 개` 열깨, `여덟 장` 여덜짱), ㄴ is inserted after 백 천 만 (`백여섯` 뱅녀섣, `만 여덟` 만녀덜), 스물 tenses 둘 셋 다섯. All 18 examples of that kind are now right (0 before);
  백열, 천열 are left out because 백열 is also 白熱. The scores above do not change (the lists have hardly any such phrases).
* `명` takes native numerals below 30 and Sino-Korean ones from 30 (`20명` 스무명, `60명` 육십명). The institute gives no fixed limit: small numbers are native, 오십 육십 칠십
  Sino-Korean, hundreds always (answers 330709 and 335094, https://korean.go.kr/front/onlineQna/onlineQnaView.do?mn_id=216&qna_seq=335094). 30 to 49 are the uncertain part.
* Counter choice is by the counter alone: `번`, `대`, `장` with two readings follow short context lists.
* Running text has no gold here; sentence-level errors (phrase breaks that block the sound changes) are not measured.
* Numbers with spaces between their groups are one number each, in a list and on both sides of a range (`2 000-3 000원` 이천에서 삼천원).

## 2026-12-25: frequent words

- `인기` has a tense k (not `인기척`). `저의` before a noun is *my*, `tɕˈʌe`.
