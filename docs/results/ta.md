# Tamil (`ta`)

Rules only (`src/ta.rs` on `src/indic.rs`). Notation is espeak-ng's (`ʌ aː i iː ʉ uː e eː o oː aɪ aʊ`, `ɻ ɭ ɳ`).

## Rules

* The pulli is written, so there is no schwa deletion: every inherent `ʌ` is read.
* The stops `க ச ட த ப` have no voiced letters. Voiceless: word-initially, doubled (`பாட்டு paːʈːʉ`), before a
  pulli + consonant (`கட்சி kʌʈtʃi`), word-finally (`ஆட் aːʈ`), after another stop or `ற்`. Voiced after a
  vowel, a nasal or a liquid / glide (`அகம் ʌɡʌm`, `பாம்பு paːmbʉ`, `அவர்கள் ʌʋʌɾɡʌɭ`). `ச` stays `tʃ`
  between vowels (the gold) and voices only after `ஞ்` (`dʒ`).
* `ற` is `r` (`ற்ற` `rː`), `ர` `ɾ`; `ந` is dental `n̪`, `ன` `n`; `ஃப ஃஜ` are `f z`.
* Stress on the first syllable (espeak also writes secondary stress; not written here).

## Accuracy vs Wiktionary (WikiPron `tam_taml_broad.tsv`)

`tools/collapse_ta.py` merges vowel-quality pairs (`ɐ ʌ ə a`, `ɪ i`, `ʊ ʉ u`), glide marks, `ɾ/r`, `ɕ/ʃ`, gemination
spelled `ː` or doubled. It does NOT merge voicing or vowel length, so the voicing rule is scored.

| set | word acc | PER |
|---|---|---|
| top 5 427 frequent gold words (wordfreq-weighted) | 99.4% | 0.3% |
| all 10 095 gold words, uniform | 98.1% | 0.3% |
| espeak-ng, frequent / all | 54.3% / 45.5% | 11.8% / 11.7% |

Rules tuned on this list (the `ச`, cluster and final-stop voicing choices were set by measuring); no held-out
split. Espeak writes no Tamil voicing at all, which is most of its gap.

Weak: compound-word boundaries (`அடிபந்தாட்டம்` starts its second word voiceless), `ஃ` other than before `ப ஜ`,
loan-word `ட` (voiced word-initially in `டாக்டர்`), `ஸ ஷ ஹ` clusters; digits stay digits.
