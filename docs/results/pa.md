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

## Accuracy vs Wiktionary (WikiPron `pan_guru_broad.tsv`, 1 360 words after the letters-only filter)

`tools/collapse_pa.py` (tone dropped unless `PA_TONE` is set) drops the gold's reduced schwa (`ə̆`, `ᵊ`), length and centring
marks, and merges `ɑ/a/ä`, `ɪ/i`, `ʊ/u`, `ɦ/h`, gemination spelled `ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 82.4% | 4.9% |
| espeak-ng (no Punjabi tone or devoicing rules) | 32.1% | 26.8% |

Tone-aware scores (`PA_TONE=class`: tone class L/H counted at the vowel before it; `PA_TONE=strict`: exact
contour and position as written), on all 1 360 words and on the 263 tone-marked gold words:

| score | all: ours / espeak | tone-marked 263: ours / espeak |
|---|---|---|
| tone dropped (old score, `PA_TONE` unset) | 82.4% / 32.1% | 67.7% / 7.2% |
| tone class + position counted | 78.2% / 31.8% | 44.9% / 4.6% |
| exact contour counted | 73.6% / 31.8% | 19.4% / 4.6% |

Rules tuned on this list; no held-out split; no frequency list exists for Punjabi in wordfreq.

Weak: the gold's contours are lexical (strict score 19.4% on tone words); the medial `ਹ` rule and the `ਅ` + C + C
schwa pattern are lexical in the gold (`ਅਹਾਰ` keeps `h`, `ਅਹਿਣ` loses it); a bindi after a long vowel is
both a nasal vowel and a consonant in the gold, the rules always emit the consonant before a stop.
