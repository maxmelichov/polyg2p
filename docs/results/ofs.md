# Old Frisian (`ofs`)

Rule file `data/rules/ofs.rules`. The law texts of the 13th to 15th century, in editions with marked length (ā, â) or as the manuscripts write them.
Marked length is read; without marks the long vowels come from a list of stems. `th` is θ, [ð] between vowels, `f` [v] and `g` [ɣ]
between vowels, `ch` x, `ia iu` rising diphthongs. A final `g` is [x], `ae oi ui` of later texts are long vowels (`baem`).
Sources: Dutch Wikipedia "Oudfries"; English Wikipedia "Old Frisian" (after Bremmer 2009 and Boutkan 2001) for the letter values, the voicing between vowels, final g
and the stress on the stem; checked against the dev part of ofs_latn_broad and wikt_ofs.

Numbers: the Wiktionary number module and the Wiktionary entries (siugun, niugun, twelif, achtatich, niguntich, ēn and twintich 21) and the
descendants listed on the Wiktionary pages of the Proto-Germanic and Proto-West Germanic numerals (thretīne, fīftīne, sextīne); siuguntīne,
niuguntīne are formed from the units.

## Accuracy

Gold: WikiPron `ofs_latn_broad` and Wiktionary `wikt_ofs`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 155 | 77.4% | 6.6% | 89.7% | 2.8% |
| test (scored once) | 43 | 44.2% | 17.8% | 51.2% | 14.7% |

## Known gaps

* Length in unmarked spelling is only partly recovered.
* `ē` is [eː]; the fronted ē from ā ([ɛː]) and short e as [æ] are not told apart.
* Number words follow Old East Frisian forms; 70 to 90 vary between texts.
