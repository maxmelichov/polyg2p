# Amis (`ami`)

Rules in `data/rules/ami.rules`, Central dialect, the official spelling of 2005. `'` is ʡ, `^` ʔ, `h` ʜ, `l` ɺ, `d` ð, `f` v between vowels and f at the
edges of a word. Stress on the last syllable.

Sources: the official spelling system of 2005 (原住民族語言書寫系統); https://zh.wikipedia.org/wiki/阿美語音系; Wikipedia "Amis language"; `so'ot`, `patek`, `mang` from the Amis Wikipedia.

## Scores

Indicative only: 18 Wiktionary entries, part of them left half spelled (`c` for t͡s). There is no collapse file.

`tools/eval_rules.py ami`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ami.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_ami | dev (16) | polyg2p | 37.5% / 20.8% | 37.5% / 20.8% | 100.0% of 4 |
| wikt_ami | test (2) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% | - |

## Known gaps

* `^` at the end of a word is taken for punctuation by the engine and lost (`cada^`).
* `d` differs between dialects (ð, ɮ, d).
