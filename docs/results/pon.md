# Pohnpeian (`pon`)

Rules in `data/rules/pon.rules`. `h` marks a long vowel, `oa` is ɔ, `d` t, `t` the laminal t̻, `s` sʲ, `pw` pʷ, `mw` mʷ. Glides that the spelling
leaves out are added (`moul` mowul). Stress on a long or closed last syllable, else on the penult.

Sources: Wikipedia "Pohnpeian language"; Wiktionary, number list for Pohnpeian (to 999,999; from 1,000,000 on the digits are read).

## Scores

Gold: Wiktionary transcriptions.

`tools/eval_rules.py pon`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pon.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_pon | dev (160) | polyg2p | 75.6% / 7.1% | 85.0% / 3.8% | 100.0% of 9 |
| wikt_pon | test (44) | polyg2p | 79.5% / 6.4% | 84.1% / 4.5% | 0.0% of 1 |

## Known gaps

* The spelling does not separate e and ɛ; the file writes ɛ.
* Sandhi between words is not made. Hundreds are formed with the prefixes of the classifier table (`riepwiki`), thousands
  likewise (`riekid`); a native speaker should check numbers over 100.
