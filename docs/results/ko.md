# Korean (`ko`)

Rules only (`src/ko.rs`), no lexicon or model. Hangul syllables are decomposed into initial,
vowel and final jamo and the sound changes of the Standard Pronunciation Rules are applied to the
syllable list before phonemes are written (liaison, final neutralisation, tensification after
obstruents, aspiration across ㅎ, nasalisation, ㄴ/ㄹ lateralisation, palatalisation before 이/히).
Hanja, jamo-only strings and Latin text are not read (the word is empty); numbers are read
Sino-Korean.

## Accuracy vs Wiktionary (WikiPron `kor_hang_narrow.tsv`)

`tools/eval_acc.py ko` with `tools/collapse_ko.py`. The collapse keeps the lenis / tense /
aspirated contrast of the stops, the vowel and the finals, and folds what is allophonic or a
transcription habit: voicing of the lenis stops, unreleased marks, vowel length, the ㅐ/ㅔ merger,
the glottal/palatal/labial allophones of ㅎ (`ɦ ç ɸ x`), `ɲ ʎ` vs `nj lj`, and a glide after
ㄴ ㄹ ㅎ ㅋ ㅈ ㅊ ㅅ.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (11 666, frequency-weighted, `wordfreq[cjk]`) | **98.5%** | 0.8% | 88.2% | 9.6% |
| every whole-Hangul headword of the gold (30 385, uniform) | **95.2%** | 0.7% | 59.1% | 9.9% |

(`tools/gold_words.py sources/kor_hang_narrow.tsv '[가-힣]+'` makes the uniform list.) The gold is
Wiktionary's narrow transcription, which already applies Wiktionary's own sound-change module, so the
agreement shows that the rules reproduce that module, not that they match a speaker.

espeak applies none of the sound changes (`국물` ɡˈuqmuɫ, `같이` ɡˈɐtɕhi, `학교` hˈɐqk-jo) and
writes tense stops as `q`, `t-`, `p-`; its large gap on the uniform list is mostly that.

## Notation

espeak's inventory: `ɐ ʌ ɯ ɛ e o u i`, `ɕ`, `dʑ`, onset `ɾ` / final `ɫ`, aspirates as stop + `h`
(`kh th ph tɕh`), `ɡ d b dʑ` between voiced sounds, `ˈ` before the vowel. Departures, on purpose:

* tense stops are `k͈ t͈ p͈ s͈ tɕ͈` (espeak's `q`, `t-`, `p-` are not systematic: `q` is also a final ㄱ);
* word-initial lenis stops are voiceless (`k t p tɕ`, as WikiPron), espeak voices ㄱ ㄷ there;
* the sound changes are made (see above); ㄹ+ㄹ is `ɫɫ`;
* stress is espeak's placement (Korean has none): `ˈ` on the first syllable with a written final
  (else the first), `ˌ` on every second syllable after it.

## Known gaps

* Lexical tensification is not predicted: Sino-Korean ㄹ + ㄷ ㅅ ㅈ (`실장`, `발달`; switching the rule on
  lowered accuracy 90.3% -> 89.9% at the time it was measured), tense ㅅ in `-성 -수`, compounds
  (`강가`), loanword tensification (`가스`).
* ㄴ-insertion in compounds (`별일` pjʌllil, `볼일`) and `ㅢ` as the genitive particle are not predicted
  (`의` is `ɯj` word-initially and `i` elsewhere).
* The remaining mismatches were sorted only down to the classes above; the rest were not audited word by word.
