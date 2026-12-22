# Rapa Nui (`rap`)

Rules in `data/rules/rap.rules`. `g`, `ng` and `ŋ` are ŋ, `ꞌ` and `'` the glottal stop. Stress on a long last vowel, else on the penult.
Numbers from ten on are the Tahitian ones that speakers use (`hoꞌe ꞌahuru mā pae`).

Sources: P. Kieviet, *A grammar of Rapa Nui* (Language Science Press 2017, CC BY 4.0), sections 2.4.1 and 4.3.1; Wikipedia "Rapa Nui language".

## Scores

Gold: Wiktionary transcriptions. There is no collapse file.

`tools/eval_rules.py rap`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_rap.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_rap | dev (89) | polyg2p | 97.8% / 0.8% | 97.8% / 0.8% |
| wikt_rap | test (27) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Known gaps

* Spanish words in Rapa Nui texts are read by the Rapa Nui rules.
