# Hindi (`hi`)

Rules only (`src/hi.rs` on the shared Brahmic decoder `src/indic.rs`; no lexicon, no model). Notation is
espeak-ng's: `c ɟ cʰ ɟʰ` for the palatal stops, `ʰ` for every aspirate, `ɾ ʋ ɽ`, `ʌ` for a stressed
schwa, nasalised vowels as vowel + U+0303.

## Rules

* Schwa deletion: word-final schwa dropped (kept after a final cluster ending in `y`, in `r` unless
  the first member is `r`, in `ñ`, in `-tva / -śva`, and in `ṣ/ś/n + nasal`; kept in `-iya`); medial
  schwa dropped left to right in VC_CV (one consonant, then a pronounced vowel), never in the first
  syllable, never before a conjunct, never straight after a written conjunct (`धन्यवाद dʰənjəʋaːd`), never straight after a deleted schwa (`लोकसभा loksəbʰa`).
  The final-cluster table was read off the Wiktionary gold (e.g. `त्र` 121 keep / 4 drop, `स्त` 0 / 44).
* `ं` before a stop is the homorganic nasal (palatal series and sibilants take dental `n`, `व` takes
  `m`, as the gold does); otherwise, and for `ँ`, the vowel is nasalised. Final `-əṃ` is `-əm`.
* Nukta letters `क़ ख़ ग़ ज़ फ़ ड़ ढ़` = `q x ɣ z f ɽ ɽʰ`; `ज्ञ` = `ɡj`; geminate aspirates lose the aspiration
  on the first half (`अच्छा ʌtcʰaː`).
* Stress mark `ˈ` sits right before the stressed vowel, after the onset, as espeak writes it (`भारत bʰˈaːɾət`); a stressed schwa is `ʌ` and keeps its nasalisation (`हँसना hˈʌ̃snaː`). Stress follows espeak's weight pattern (final CVːC / CVCC, else last heavy non-final syllable, else first).
  Secondary stress is not written.

## Accuracy vs Wiktionary (WikiPron `hin_deva_broad.tsv`)

Through `tools/collapse_hi.py` (merges vowel length, `ɑ/a`, `ʌ/ə`, `ɪ/i`, `ʊ/u`, `h/ɦ`, `c/tʃ`, `ɟ/dʒ`,
r-sounds, aspirate spelling and dental marks; keeps aspiration, nasal vowels, retroflexes, nukta).

| set | word acc | PER |
|---|---|---|
| top 11 385 frequent gold words (wordfreq-weighted) | 98.9% | 1.2% |
| all 30 377 gold words, uniform | 89.7% | 2.1% |
| espeak-ng, frequent / all | 93.3% / 73.6% | 4.2% / 5.2% |

The final-cluster rule and the anusvara places were tuned on this same gold, so the numbers are
optimistic; there is no held-out split. Stress is not in the gold and is unscored.

Weak: the gold has real disagreement in medial schwa (`समझने` keeps the `ma` schwa, `लोकसभा` the `sa`
schwa: a left-to-right and a right-to-left word in one list); morphological suffix boundaries are not
modelled; `ऐ` is `ɛː` where some Wiktionary entries write `əi`.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Re-measured on 2026-12-04 after the changes below (`tools/eval_acc.py hi --all`).

The collapse no longer merges the nukta flaps `ɽ ɽʰ` into `ɾ` (the docstring said they stayed distinct); this lowers the espeak row, which writes `ɾ` there, and leaves ours unchanged.

## Numbers and symbols

`cardinal()` returns real number words (Indian system: lakh, crore, arab, kharab; full 0-99 list, `सौ` hundreds); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits (and the sentence-final danda) need the shared tokenizer: `indic::ascii_digits` is the
conversion, but `text.rs` does not call it yet.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.
