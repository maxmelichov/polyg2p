# Punjabi (`pa`, Gurmukhi)

Rules only (`src/pa.rs` on `src/indic.rs`). Notation is espeak-ng's.

## Rules

* Tone is written with Chao letters (`˥ ˩`, ids 233-237 of the model vocabulary; checked against
  `CHAR_TO_ID`, and `fold.rs` leaves them alone). `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially with
  LOW `˩` on the next vowel (`ਘਾਤ kaː˩t`); medially they are plain voiced with HIGH `˥` on the vowel before
  (`ਸੋਧਣਾ soː˥dɳaː`); a medial / final `ਹ` and `੍ਹ` is silent with HIGH `˥` on the vowel before
  (`ਇਹ ɪ˥`, `ਕਾਹਵਾ kaː˥ʋaː`); an initial `ਹ` stays `ɦ`, no tone.
* Notation: one contour, written right after the tone-bearing vowel. In the 263 tone-marked gold words the
  tone follows a vowel in 220 of 276 marks (the rest follow a coda consonant), so vowel-final is the majority.
  Contours in the gold are lexical and scattered (`˥` 62, `˦` 53, `˩˥` 42, `˨` 34, `˩` 33, `˥˩` 31); I picked the
  most frequent single contour per class that also scored best strictly: `˩` (low) and `˥` (high). The gold's
  class split follows the rules in the majority (initial aspirate: low 47 / high 17; `ਹ`: high about 75%;
  medial aspirate: high 31 / low 22).
* `ੱ` (addak) makes the next consonant long; `ੰ` / `ਂ` are the homorganic nasal before a stop and
  nasalise the vowel elsewhere; `ਁ` nasalises.
* Schwa: final dropped, medial dropped left to right in VC_CV (never in the first syllable, never straight
  after a dropped one). Nukta letters `ਸ਼ ਖ਼ ਗ਼ ਜ਼ ਫ਼ ਲ਼ ੜ` = `ʃ x ɣ z f ɭ ɽ`. Stress on the first syllable.

## 2026-12-22: vowels next to a lost ਹ

`-ਹਿ` is `ɛː` (`ਸ਼ਹਿਰ ʃɛː˥ɾ`), `-ਹੁ` `ɔː` (`ਬਹੁਤ bɔː˥t`), `ਿਹ` `eː` (`ਇਹ eː˥`), `ੁਹ` `oː` (`ਉਹ oː˥`), all with the high tone; `ਹ` is read before a long vowel (`ਬਿਹਾਰ bɪɦaːɾ`), but not after `ੁ`.

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 1 360 (tuned on), tone dropped | 83.2% | 85.6% | 32.1% |
| the same, tone class of the word (high / low / none) | 93.2% | 94.4% | not measured |
| schwa slots of a dictionary list, test (4 384 words, scored once), all / medial | 91.1% / 91.5% | 91.1% / 91.5% | not measured |

The dictionary list comes from the data of Arora et al. 2020 (evaluation only). Words with `ਹਿ ਹੁ ਿਹ ੁਹ` are left out of it, because the output has one
vowel where the list has two slots; so it shows only that nothing else moved. No open tone lexicon was found.

## Accuracy vs Wiktionary (WikiPron `pan_guru_broad.tsv`, 1 360 words after the letters-only filter)

`tools/collapse_pa.py` (tone dropped unless `PA_TONE` is set) drops the gold's reduced schwa (`ə̆`, `ᵊ`), length and centring
marks, and merges `ɑ/a/ä`, `ɪ/i`, `ʊ/u`, `ɦ/h`, gemination spelled `ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 83.2% | 4.7% |
| espeak-ng (no Punjabi tone or devoicing rules) | 32.1% | 26.8% |

Tone-aware scores (`PA_TONE=class`: tone class L/H counted at the vowel before it; `PA_TONE=strict`: exact
contour and position as written), on all 1 360 words and on the 227 distinct tone-marked gold words:

| score | all: ours / espeak | tone-marked 227: ours / espeak |
|---|---|---|
| tone dropped (`PA_TONE` unset) | 83.2% / 32.1% | 68.3% / 6.6% |
| tone class + position counted | 79.0% / 31.8% | 47.6% / 4.4% |
| exact contour counted | 74.5% / 31.8% | 20.3% / 4.4% |

Rules tuned on this list; no held-out split (see below); no frequency list exists for Punjabi in wordfreq.

Weak: the gold's contours are lexical (strict score 20.3% on tone words); the medial `ਹ` rule and the `ਅ` + C + C
schwa pattern are lexical in the gold (`ਅਹਾਰ` keeps `h`, `ਅਹਿਣ` loses it); a bindi after a long vowel is
both a nasal vowel and a consonant in the gold, the rules always emit the consonant before a stop.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py pa --all`).

`ਕ਼` is `q` (`ਕ਼ਿਸਮ qɪsəm`), joining the other nukta letters; `ˈ` is written before the first vowel.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Punjabi's 0-99 list, `ਸੌ`, `ਹਜ਼ਾਰ`, `ਲੱਖ`, `ਕਰੋੜ`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
