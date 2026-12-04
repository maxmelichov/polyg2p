# Nepali (`ne`)

Rules only (`src/ne.rs`; Brahmic decoder `src/indic.rs`, segment / stress code of `src/hi.rs`).
Notation is espeak-ng's (`ʌ` stressed / `ə` unstressed inherent vowel).

## Rules

* Inherent vowel `ʌ`; `ऐ औ` are `ʌi ʌu`; `ऋ` `ri`; no vowel length.
* `च छ ज झ` = `ts tsʰ dz dzʰ`; `श ष स` = `s`; `व` = `w`, `b` after a nasal (`संवाद`).
* No medial schwa deletion. The final schwa is dropped after a vowel or a single consonant and kept after
  a conjunct or `ं`+C. Counts on the gold: after a vowel sign 354 dropped / 66 kept; after cons+schwa
  173 / 13; after a cluster 38 / 96.
* `न्` and `ं` take the place of a following stop (`झन्डा ɳɖ`); geminate `च्छ` is `t` + `tsʰ`; `ट ठ ड`
  after `स्` are dental in loans (`इस्टोनिया`).

## Accuracy vs Wiktionary (WikiPron `nep_deva_narrow.tsv`, 2 081 words after the letters-only filter)

The only Nepali list is narrow, so `tools/collapse_ne.py` drops breathy-voice, release, glide and centring
marks, merges length and `ʌ/ə/ɐ`, and drops aspiration on voiced stops (the gold writes it as breathy
voice on the vowel in some entries and as `ʱ` in others).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 71.6% | 7.3% |
| espeak-ng | 44.0% | 21.0% |

Weakest of the set: the list holds several spellings / dialect variants per word and lexical choices
the rules cannot see (`व` as `b` or `w`, `ड` as `ɽ` in coda, final `ə` after a vowel sign, `ya` -> `e`).
No held-out split; rules were tuned on this list.
