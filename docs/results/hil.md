# Hiligaynon (`hil`)

Rules in `data/rules/hil.rules`, Iloilo/Bacolod standard. Glottal stop before a first vowel, between vowels and for a hyphen before a
vowel; accents of careful texts are read (`á` stress, `à` final `ʔ`, `â` both). The national norm writes o in the last syllable but u before
a last glottal stop (`madamu` madámuʔ), and in roots of two syllables `tahod` is táhod, `tahud` tahúd: both are read from plain texts. Other
words: stress on a closed penult, on the last syllable of loans in `-yon -l -r`, else on the penult; pronouns and numerals from the
descriptions. Native numbers (`duha ka napulo kag isa`).

Sources: Komisyon sa Wikang Filipino, "Ortograpiya sang Hiligaynon"; Wikipedia "Hiligaynon language".

## Scores

`tools/eval_rules.py hil`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_hil.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| hil_latn_broad | dev (378) | polyg2p | 87.3% / 2.3% | 95.2% / 0.9% |
| hil_latn_broad | test (88) | polyg2p | 92.0% / 1.3% | 100.0% / 0.0% |

The dev row is of the present rules (o and u of the last syllable changed after the test); the test row was measured with the rules of 2026-12-22.

## Stress

358 words and roots carry their stress and final glottal stop from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database
(CC BY 4.0), also with the usual prefixes and suffixes. A word on which the sources disagree is left out; so are `basa` (wet; also "read") and `tubo` (sugar cane; also "grow"). A root with a prefix can be spelled like another word
(*ulang* and *magulang*, which is in the list). Roots that the lists write with `u` in the last syllable are entered with `o` as well, since texts have both.

Reference: the stress marks of the English Wiktionary (evaluation only, words of the test split left out). A third of the words was set aside and
not looked at. Before the list → with it, 2026-12-24:

| words | place of the stress | stress and final glottal stop |
|---|---|---|
| seen (247) | 73.7 → 77.7% | 71.3 → 74.9% |
| unseen (141) | 73.8 → 78.0% | 70.2 → 74.5% |

## Known gaps

* The final glottal stop after a, i, o and the stress of roots outside the list: not in the spelling.
