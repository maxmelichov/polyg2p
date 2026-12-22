# Nias (`nia`)

Rules in `data/rules/nia.rules`, northern variety. `ö` is ɤ, `kh` x, `'` ʔ, `w` v, `ŵ` w. Stress on the penult.

Sources: Wikipedia "Nias language"; the number words from years and counts in the Nias Wikipedia (`sara ngahönö a siŵa ngaotu a önö ngafulu a önö`).

## Scores

Gold: Wiktionary transcriptions (few test words). There is no collapse file.

`tools/eval_rules.py nia`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_nia.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_nia | dev (55) | polyg2p | 90.9% / 3.5% | 90.9% / 3.5% | 96.1% of 51 |
| wikt_nia | test (9) | polyg2p | 88.9% / 2.9% | 88.9% / 2.9% | 85.7% of 7 |

## Known gaps

* `mb` and `ndr` are written mb, ndr; their release (trilled or not) differs from place to place.
