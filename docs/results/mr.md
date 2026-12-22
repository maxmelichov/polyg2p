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

## 2026-12-22: anusvara, -पणा

`ं` before `र व श ष स ह` is a nasal vowel with a `u` glide (`संस्कार sə̃uskaɾ`), before `य` with an `i` glide (`संयम sə̃ijəm`). The nouns in `-पणा` and
the words in `-पती` keep the schwa of the ending (`दमटपणा dəməʈpəɳa`, `गणपती ɡəɳpəti`; Wiktionary's list has `ɡəɳəpti`), and so do the adverbs in `-पणे` (`पूर्णपणे`), but not
the infinitives of short stems in `प` (`करपणे kəɾəpɳe`).

| set | before | after | espeak-ng |
|---|---|---|---|
| Wiktionary, all 4 268 (tuned on) | 95.0% | 95.8% | 69.1% |

`tools/collapse_mr.py` merges the two spellings of the glides; old and new numbers use it. No independent list with an open licence was found.

## Accuracy vs Wiktionary (WikiPron `mar_deva_broad.tsv`, 4 268 words after the letters-only filter)

Through `tools/collapse_mr.py` (merges `ts/tɕ`, `dz/dʑ`, `ɕ/ʃ`, vowel quality pairs, aspirate spelling).

| set | word acc | PER |
|---|---|---|
| all gold words, uniform | 95.8% | 0.8% |
| espeak-ng | 69.1% | 7.1% |

No frequency list exists for Marathi in wordfreq, so no frequency-weighted number. The two final-schwa
and after-cluster rules were chosen by measuring on this same gold (87.0 -> 90.4 -> 94.5), so the
number is optimistic; there is no held-out split.

Weak: the gold is inconsistent about medial schwa after the first syllable (`अडणे` keeps it, `कळणे`
drops it) and about `ts` vs `tɕ` (not scored: the collapse merges them); visarga is `h` where the gold
writes a breathy vowel.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py mr --all`).

Stress `ˈ` is written before the stressed vowel (espeak placement); a stressed schwa keeps its nasalisation.

## Numbers and symbols

`cardinal()` returns real number words (Indian system with Marathi's own 0-99 list, `शंभर` / `-शे` hundreds, `कोटी`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
