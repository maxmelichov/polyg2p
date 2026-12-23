# Tahitian (`ty`)

Rules in `data/rules/ty.rules`, for the spelling of the Tahitian Academy. `f`, `v` are ɸ, β after o and u, `h` is ʃ between i and o, u.
Stress: the last long vowel or diphthong (`tāpōnē`, `paraoa`, `fārerei`), else the penult; `-raʼa` does not move it; a last vowel that
repeats the one before the glottal stop does not count (`ariʼi`).

Sources: Direction de la culture et du patrimoine, "L'accent" (service-public.pf/dcp, in French; stress); Wikipedia "Tahitian language"; Omniglot, numbers in Tahitian.

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py ty`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ty.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_ty | dev (7) | polyg2p | 85.7% / 4.2% | 85.7% / 4.2% |
| wikt_ty | test (3) | polyg2p | 66.7% / 7.1% | 66.7% / 7.1% |

## Known gaps

* Everyday texts leave out ʼeta and tārava; then the glottal stops and long vowels are lost.
