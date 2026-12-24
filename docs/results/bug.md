# Buginese (`bug`)

Rules in `data/rules/bug.rules`, Latin letters. `é` is e, `e` ə, `ʼ` or `q` ʔ, double consonants are long.

Sources: Wikipedia "Buginese language" (sounds, spelling, numbers).

## Scores

Indicative only: a handful of Wiktionary entries. There is no collapse file. The entries in the Lontara script are left out.

`tools/eval_rules.py bug`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bug.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_bug_latn.tsv | dev (11) | polyg2p | 81.8% / 6.9% | 81.8% / 6.9% | 100.0% of 9 |
| wikt_bug_latn.tsv | test (4) | polyg2p | 75.0% / 2.9% | 75.0% / 2.9% | 0.0% of 1 |

## Known gaps

* Texts that write `e` for é get ə.
* The Lontara script leaves out final consonants and length; it is not covered.

2026-12-23: doubled `b d g j` are written long (`bː dː ɡː ɟː`) as the other doubled consonants are.
