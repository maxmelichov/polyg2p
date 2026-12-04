# Punjabi (`pa`, Gurmukhi)

Rules only (`src/pa.rs` on `src/indic.rs`). Notation is espeak-ng's.

## Rules

* Tones are not written: the model vocabulary has no tone letters and espeak writes none. What is kept is
  their segmental trace: `ਘ ਝ ਢ ਧ ਭ` are voiceless unaspirated word-initially (`ਭਾਦੋਂ pˈaːdõː`) and plain voiced
  elsewhere (`ਸੋਧਣਾ`); `ਹ` is silent after a vowel or a virama.
* `ੱ` (addak) makes the next consonant long; `ੰ` / `ਂ` are the homorganic nasal before a stop and
  nasalise the vowel elsewhere; `ਁ` nasalises.
* Schwa: final dropped, medial dropped left to right in VC_CV (never in the first syllable, never straight
  after a dropped one). Nukta letters `ਸ਼ ਖ਼ ਗ਼ ਜ਼ ਫ਼ ਲ਼ ੜ` = `ʃ x ɣ z f ɭ ɽ`. Stress on the first syllable.

## Accuracy vs Wiktionary (WikiPron `pan_guru_broad.tsv`, 1 360 words after the letters-only filter)

`tools/collapse_pa.py` drops the gold's tone letters and reduced schwa (`ə̆`, `ᵊ`), length and centring
marks, and merges `ɑ/a/ä`, `ɪ/i`, `ʊ/u`, `ɦ/h`, gemination spelled `ː` or doubled.

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 82.4% | 4.9% |
| espeak-ng (no Punjabi tone or devoicing rules) | 32.1% | 26.8% |

Rules tuned on this list; no held-out split; no frequency list exists for Punjabi in wordfreq.

Weak: tone is not output at all (so the score ignores it too); the medial `ਹ` rule and the `ਅ` + C + C
schwa pattern are lexical in the gold (`ਅਹਾਰ` keeps `h`, `ਅਹਿਣ` loses it); a bindi after a long vowel is
both a nasal vowel and a consonant in the gold, the rules always emit the consonant before a stop.
