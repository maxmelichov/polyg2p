# Uzbek (`uz`)

Rules only (`src/uz.rs`), Latin script (`oʻ gʻ` with any of the apostrophe characters in use), no
lexicon. `sh ch ng` are digraphs, `ng` is `ŋɡ` before a vowel (`menga`) and `ŋ` elsewhere (`tong`),
`n`+`gʻ` is two sounds (`toʻngʻiz`), `x` is `χ`, `j` is `dʒ`, `y` is `j`, the tutuq belgisi is `ʔ`,
`o` is `ɒ` and `oʻ` is `o`. Stress is the last syllable.

## Accuracy: unmeasured (330 gold words)

The WikiPron files for Uzbek are tiny (`uzb_latn_broad.tsv` 345 entries, `uzb_latn_narrow.tsv` 234), so
this is below the 500-word line: the figure below is indicative only, not an accuracy claim.

| set | polyg2p word acc | espeak word acc |
|---|---|---|
| all Latin-letter gold headwords (330, uniform; `tools/collapse_uz.py`) | 96.1% (PER 0.9%) | 39.1% (PER 16.5%) |

The rules were written from the orthography, not fitted to this file, with two exceptions: the `ng`
before a vowel rule and the `ng` + `gʻ` rule came from looking at the first diff. The gold is mostly
place names and loans, so the native vocabulary is not tested.

espeak-ng's `uz` voice was compared and not followed: it writes `a` as `æ` or `ɑ` by a harmony it
applies unevenly, `o` as `ɑ`, `i` as `y`, and leaves a raw `S` for `sh` in some words (`chiroyli`
tSyɾˈɑjɫy), so its 39% is mostly notation. Vowels follow the Wiktionary broad symbols instead.

## Known gaps

* No vowel harmony or reduction (`a` is not lowered, `i` is not centralised).
* Stress is always final; the exceptions (particles, some loans) are not listed.
* Russian loans keep their spelling reading (`Rossiya`, which the gold writes with a Russian reduction).
