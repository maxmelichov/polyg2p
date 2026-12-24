# Waray (`war`)

Rules in `data/rules/war.rules`, Tacloban standard. Glottal stop before a first vowel and between vowels; accents of careful texts are
read, and `ë` (ə, Eastern Samar). Numbers are native to ten and Spanish from eleven on (`baynte singko`), hundreds and thousands with `gatos`, `yukot`.

Sources: Wikipedia "Waray language" (phonology, numbers); Komisyon sa Wikang Filipino, "Ortograpiya han Waray".

## Scores

`tools/eval_rules.py war`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_war.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| war_latn_broad | dev (311) | polyg2p | 85.9% / 2.7% | 96.5% / 0.9% |
| war_latn_broad | test (69) | polyg2p | 85.5% / 2.7% | 95.7% / 1.0% |

## Stress

181 words and roots carry their stress and final glottal stop from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database
(CC BY 4.0), also with the usual prefixes and suffixes. A closed syllable before the last one leaves the stress to the last (`baktin`, all 28 such words of the dictionary), but not in loans, among them those in -tro, -bro, -bra, -nko (`kuwatro`, `singko`: read as in Cebuano, no Waray source opened). `tubo` is left out: sugar cane and "grow", on which the two sources disagree.

Reference: the stress marks of the English Wiktionary (evaluation only, words of the test split left out). A third of the words was set aside and
not looked at. Before the list → with it, 2026-12-24:

| words | place of the stress | stress and final glottal stop |
|---|---|---|
| seen (208) | 52.4 → 71.2% | 50.0 → 69.2% |
| unseen (98) | 46.9 → 61.2% | 43.9 → 56.1% |

## Known gaps

* The final glottal stop and the stress of roots outside the list (181 is few): not in the spelling.
