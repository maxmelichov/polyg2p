# Tamil (`ta`)

Rules only (`src/ta.rs` on `src/indic.rs`). Notation is espeak-ng's (`ʌ aː i iː ʉ uː e eː o oː aɪ aʊ`, `ɻ ɭ ɳ`).

## Rules

* The pulli is written, so there is no schwa deletion: every inherent `ʌ` is read.
* The stops `க ச ட த ப` have no voiced letters. Voiceless: word-initially, doubled (`பாட்டு paːʈːʉ`), before a
  pulli + consonant (`கட்சி kʌʈtʃi`), word-finally (`ஆட் aːʈ`), after another stop or `ற்`. Voiced after a
  vowel, a nasal or a liquid / glide (`அகம் ʌɡʌm`, `பாம்பு paːmbʉ`, `அவர்கள் ʌʋʌɾɡʌɭ`). `ச` is `tʃ` only
  after a stop or `ற்`, doubled or before a stop; `dʒ` after `ஞ்`; `s` word-initially and between vowels
  (`அரசு ʌɾʌsʉ`, `சொல் sol`), as in standard spoken Tamil. The Wiktionary gold writes `tʃ` there, so the
  word scores below count these as errors.
* `ற` is `r` (`ற்ற` `rː`), `ர` `ɾ`; `ந` is dental `n̪`, `ன` `n`; `ஃப ஃஜ` are `f z`.
* Stress on the first syllable (espeak also writes secondary stress; not written here).

## Accuracy vs Wiktionary (WikiPron `tam_taml_broad.tsv`)

`tools/collapse_ta.py` merges vowel-quality pairs (`ɐ ʌ ə a`, `ɪ i`, `ʊ ʉ u`), glide marks, `ɾ/r`, `ɕ/ʃ`, gemination
spelled `ː` or doubled. It does NOT merge voicing or vowel length, so the voicing rule is scored.

| set | word acc | PER |
|---|---|---|
| top 5 427 frequent gold words (wordfreq-weighted) | 91.5% | 4.0% |
| all 10 095 gold words, uniform | 83.1% | 4.2% |
| espeak-ng, frequent / all | 54.3% / 45.5% | 11.8% / 11.7% |

Rules tuned on this list (the `ச`, cluster and final-stop voicing choices were set by measuring); no held-out
split. Espeak writes no Tamil voicing at all, which is most of its gap.

Weak: compound-word boundaries (`அடிபந்தாட்டம்` starts its second word voiceless), `ஃ` other than before `ப ஜ`,
loan-word `ட` (voiced word-initially in `டாக்டர்`), `ஸ ஷ ஹ` clusters.

## Scores are in-sample

The rules were written and tuned against the same Wiktionary list the scores above come from; there is no held-out
split, so the numbers are optimistic and say how well the rules reproduce that list, not how they generalise.
Stress is not in the gold and is unscored. Measured on 2026-12-23 (`tools/eval_acc.py ta --all`).
On 2026-12-04 it was 99.4% and 98.1%: a
single `ச` at the start and between vowels was then `tʃ`, as in the list; since 2026-12-22 it is `s`, as in standard spoken Tamil. With that one letter taken as equal the second row is 97.9%.

`ˈ` is written before the first vowel (espeak placement).

## Numbers and symbols

`cardinal()` returns real number words (compounding: tens and hundreds take a stem before a following number (`இருபத்து ஒன்று`, `நூற்று ஒன்று`), `ஆயிரம்`, `லட்சம்`, `கோடி`); each is read back through `word`, so digits, years, percentages
and amounts are spoken (they used to be dropped). `DECIMAL` is the word read for the decimal point and `symbol()` has
`% $ € £ & + @ ° = ¥`. Numbers the scale words do not reach are read digit by digit. The tables were written from
standard references for the language and are covered by `numbers` unit tests; a native-speaker pass is still open.
Native-script digits are converted to ASCII digits before tokenizing, and the sentence-final danda is read as a full stop.

`LETTERS` holds the English letter names as read in running text (ए बी सी style, spelled in the language's script and phonemized by its own rules), for acronyms.

## 2026-12-23

- Endings after digits join the number word: `5-வது`, `5 ஆம்`, `1995-இல்`, `10-ம்`, also after a grouped number (`1,000-வது` ஆயிரத்தாவது; ordinals of the Unicode CLDR).
