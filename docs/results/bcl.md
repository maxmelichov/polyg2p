# Central Bikol (`bcl`, also `bik`)

Rules in `data/rules/bcl.rules`, the Naga standard (h is kept; Legazpi drops it). Glottal stop before a first vowel, between vowels and
for a hyphen before a vowel; `ly` is `ʎ`, `ts` `tʃ`, `dy` `dʒ` in loans. Native numbers with the linkers `-ng`, `na` and `may`.

Eleven frequent words follow the accents of the KWF guide (`bako` bakˈoʔ, `kundi`, `tano`, `ama`, `ina`, `luha`).

Sources: KWF, "Giya sa Ortograpiyang Bikol" (2012, https://kwfwikaatkultura.ph/wp-content/uploads/2025/07/Bikol.pdf); Wikipedia "Central Bikol"; Wiktionary, number list for Bikol Central; Central Bikol Wikipedia (sero, milyon, bilyon).

## Scores

`tools/eval_rules.py bcl`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_bcl.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| bcl_latn_broad | dev (3862), 2026-12-23 | polyg2p | 85.6% / 2.4% | 96.0% / 0.7% |
| bcl_latn_broad | test (931) | polyg2p | 84.1% / 2.6% | 96.0% / 0.7% |

## Stress

831 words and roots carry their stress and final glottal stop from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database
(CC BY 4.0), also with the usual prefixes and suffixes. A root with a prefix or the linker -ng can be spelled like another word (*taba* + ng and *tabang* "help", *gurang* and *magurang*): such words are in the list themselves
where the dictionaries have them or a text showed them, others get the wrong stress. A word on which the two sources disagree is left out. A closed syllable before the last one leaves the stress to the last (`aldaw`, 97% of 273 such words of the dictionary), but not in loans (`barko`,
`setyembre`). For doubled roots (`bagbag`) the dictionary has the last syllable in all 36, the Wiktionary entries the first in all 33 seen here; the
dictionary is followed.

Reference: the stress marks of the English Wiktionary (evaluation only, words of the test split left out). A third of the words was set aside and
not looked at. Before the list → with it, 2026-12-24:

| words | place of the stress | stress and final glottal stop |
|---|---|---|
| seen (2571) | 57.3 → 71.9% | 53.9 → 67.4% |
| unseen (1275) | 59.1 → 72.6% | 55.1 → 67.6% |

## Known gaps

* Stress and final glottal stop of roots outside the list, and the glottal stop before a consonant (`hibog` hiʔboɡ): not in the spelling.
