# Gujarati (`gu`)

Rules only (`src/gu.rs`; Brahmic decoder `src/indic.rs`, segment / stress code of `src/hi.rs`). Notation is espeak-ng's.

## Rules

* Inherent vowel `ə`; `આ` `a`; `ે ો` `eː oː`; `ઍ ઑ` `ɛ ɔ`; `ઐ ઔ` `əi əu`; `ું` is `ũ`.
* Schwa: final dropped (also after a conjunct, as the gold has it); medial dropped left to right in VC_CV,
  never in the first syllable, never straight after a dropped one.
* `ડ` is the flap `ɽ` unless word-initial, doubled or after a nasal; `ળ` `ɭ`; `ક્ષ` `kʂ`; `જ્ઞ` `ɡn`.
* `ં` is the homorganic nasal before a stop (`ɲ` before a palatal), a nasalised vowel elsewhere; geminate
  aspirates lose the aspiration on the first half.

## Accuracy vs Wiktionary (WikiPron `guj_gujr_broad.tsv`, 4 086 words after the letters-only filter)

`tools/collapse_gu.py` is the Hindi collapse (length, `ɑ/a`, `ʌ/ə`, `ɪ/i`, `ʊ/u`, `h/ɦ`, `c/tʃ`, `ɟ/dʒ`, r-sounds, aspirate
spelling `ʰ/ʱ`; keeps aspiration, nasal vowels, retroflexes).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 83.7% | 3.5% |
| espeak-ng | 64.6% | 7.9% |

No Gujarati frequency list in wordfreq, so no frequency-weighted number. Rules tuned on this list (the
final-cluster and flap rules were chosen by measuring); no held-out split.

Weak: second-syllable schwa after an initial `અ` is lexical in the gold (`અટકવું` keeps it, `અખબાર` loses
it); consecutive deletions (`કરડવું`) are not modelled; digits stay digits.
