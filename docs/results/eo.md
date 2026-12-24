# Esperanto (`eo`)

Rules only (`src/eo.rs`); the orthography is strictly phonemic. espeak-ng's `eo` notation: `ĉ ĝ ĥ ĵ ŝ`
`tʃ dʒ x ʒ ʃ`, `c` `ts`, `ɪ ʊ` for `j ŭ` after a vowel (one syllable: `kaj` kˈaɪ), penultimate
stress with `ˌ` on odd syllables at least two before it (`esperanto` ˌesperˈanto, `videokameraojn`
vˌideˌokamerˈaoɪn; the pattern is espeak's, read off 4 000 headwords). The x-system spelling
(`cx gx hx jx sx ux`) is read as `ĉ ĝ ĥ ĵ ŝ ŭ`.

## Accuracy vs Wiktionary (WikiPron `epo_latn_broad.tsv`)

`tools/eval_acc.py eo` with `tools/collapse_eo.py` (the gold's `i̯ u̯` glides, espeak's `ɪ ʊ` and `j w`
after a vowel are one symbol).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (853, weighted by English word frequencies: wordfreq has no Esperanto list) | 99.9% | 0.1% | 99.9% | 0.2% |
| all gold headwords of the alphabet (41 245, uniform; `--all`) | 99.8% | 0.0% | 99.8% | 0.0% |

Both systems are at the ceiling of this gold: the language has no pronunciation ambiguity to resolve.
The remaining mismatches are the gold's voicing assimilation in clusters (`abstini` apstini, `ekz-`
egz-, `cicisbeo` -zb-), which is allowed but not prescribed (the Fundamento gives `b` and `s` their own
values), and h-system spellings (`chapelo`). Neither is applied, as espeak does not.

Stress is espeak's and the rule of the language (penultimate); `ˌ` placement is espeak's convention.

## 2026-12-23: faults of the text pass

Abbreviations ktp. k.t.p. ekz. t.e. d-ro s-ro s-ino n-ro; the currency noun is plural after a number (kvin eŭroj).
