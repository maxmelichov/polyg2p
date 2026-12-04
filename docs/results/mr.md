# Marathi (`mr`)

Rules only (`src/mr.rs`; the Brahmic decoder `src/indic.rs` and the segment / stress code of `src/hi.rs`).
Notation is espeak-ng's, with no vowel length in the output (Marathi has none).

## Rules

* `ऐ औ` are `əi əu`, `ऋ` is `ɾu`; `ळ` is `ɭ`; `च ज झ` are `ts dz` (written `ʦ ʣ`) before a back vowel or a
  consonant and `c ɟ` before `i e`; `न्ह म्ह ल्ह` are aspirated sonorants (`आम्ही amʰi`).
* Schwa: the final one is dropped, except after a conjunct or `ं` + consonant (`अंग ʌŋɡə`, `अर्थ`); a
  medial one is dropped right to left in VC_CV (`गणपती ɡəɳʌpti`), never in the first syllable, never
  after a written conjunct, never before a conjunct.
* `ं` is homorganic before a stop, a nasalised vowel elsewhere. Stress as in `hi` (espeak's weight pattern).

## Accuracy vs Wiktionary (WikiPron `mar_deva_broad.tsv`, 4 268 words after the letters-only filter)

Through `tools/collapse_mr.py` (merges `ts/tɕ`, `dz/dʑ`, `ɕ/ʃ`, vowel quality pairs, aspirate spelling).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 94.5% | 1.0% |
| espeak-ng | 69.0% | 7.2% |

No frequency list exists for Marathi in wordfreq, so no frequency-weighted number. The two final-schwa
and after-cluster rules were chosen by measuring on this same gold (87.0 -> 90.4 -> 94.5), so the
number is optimistic; there is no held-out split.

Weak: the gold is inconsistent about medial schwa after the first syllable (`अडणे` keeps it, `कळणे`
drops it) and about `ts` vs `tɕ` (not scored: the collapse merges them); visarga is `h` where the gold
writes a breathy vowel; digits stay digits.
