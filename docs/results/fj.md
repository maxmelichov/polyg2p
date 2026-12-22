# Fijian (`fj`)

Rules in `data/rules/fj.rules`, the standard based on Bau. `b d q dr` are prenasalised (mb nd ŋɡ ɳɖ), `c` is ð, `g` ŋ, `v` β; `ti`, `di` are t͡ʃi, nd͡ʒi.
Stress on a long last vowel or a last diphthong, else on the penult.

Sources: Wikipedia "Fijian language"; Omniglot, numbers in Fijian.

## Scores

Indicative only: under 50 Wiktionary entries.

`tools/eval_rules.py fj`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_fj.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_fj | dev (37) | polyg2p | 64.9% / 11.0% | 86.5% / 3.5% |
| wikt_fj | test (10) | polyg2p | 70.0% / 7.1% | 100.0% / 0.0% |

## Known gaps

* Vowel length is phonemic but not written in ordinary texts, so it is missing, and with it the stress on long last vowels.
