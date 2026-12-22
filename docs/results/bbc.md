# Toba Batak (`bbc`)

Rules in `data/rules/bbc.rules`, Latin letters. A nasal and a following stop are one long stop (`ende` ɛdːɛ, `dengke` dɛkːɛ), as is a consonant with
the `h` of `-hon`.

Sources: Wikipedia "Toba Batak language" (after Nababan), id.wikipedia "Bahasa Batak Toba"; Omniglot, numbers in Toba Batak.

## Scores

Indicative only: a handful of Wiktionary entries. There is no collapse file.

`tools/eval_rules.py bbc`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bbc.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_bbc | dev (13) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% | 88.9% of 9 |
| wikt_bbc | test (3) | polyg2p | 33.3% / 18.8% | 33.3% / 18.8% | 100.0% of 1 |

## Known gaps

* e ɛ and o ɔ are not separated by the spelling; the file writes ɛ ɔ.
* The stress is phonemic (`tibbo` height, high) and unwritten; the file puts it on the penult.
