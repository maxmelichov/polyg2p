# North Frisian (Föhr and Amrum) (`frr`)

Rule file `data/rules/frr.rules`: Fering-Öömrang, the island dialects of Föhr and Amrum. `frr-mooring` (mainland) and `frr-sylt` build on it.
Double letters are long, single vowels short; `ia ua` iɐ̯ uɐ̯; `tj dj nj lj` palatal, `sj` ʃ; g at the end [x] or [ç]; r after a vowel [ɐ̯], before t k p [x].
`öi` øɪ̯.

Sources: German Wikipedia "Nordfriesische Sprache" and "Öömrang"; English Wikipedia "North Frisian language". Checked against the dev part of frr_latn_narrow and
wikt_frr.

Numbers: the Wiktionary number module for Föhr-Amrum (1 to 99, the unit first with -an-), hunert and düüsen from the Wiktionary entries.

## Accuracy

Gold: Wiktionary `wikt_frr`, the rows tagged with this dialect only (a small set: mark as indicative), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 81 | 70.4% | 12.5% | 100.0% | 0.0% |
| test (scored once) | 18 | 88.9% | 8.2% | 94.4% | 2.7% |

## Known gaps

* The header lists the whole gold files, which mix the dialects; scores below use the rows of this dialect.
* `ai` is [aːɪ̯] or [ɔɪ̯] (Föhr east and west); [aːɪ̯] is used.
* Aspiration of p t k is not written.
