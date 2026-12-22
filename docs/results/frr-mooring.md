# North Frisian (Mooring) (`frr-mooring`)

Rule file `data/rules/frr-mooring.rules`, on top of `frr.rules`: the dialect of the Bökingharde on the mainland. `å åå` ɔ ɔː, `ou` ɔʊ̯, `ai` aɪ̯, r before t k p [ɐ̯],
s between vowels [z]. Letter values written from general knowledge, no source opened; checked against the dev part of
wikt_frr (rows of this dialect).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "North Frisian" (A. Walker), to 2000: dörti, sösti, söwenti;
hunert and duusend as in the Wiktionary entries, which write dorti, süsti, soowenti.

## Accuracy

Gold: Wiktionary `wikt_frr`, the rows tagged with this dialect only (a small set: mark as indicative), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 99 | 56.6% | 14.5% | 96.0% | 1.1% |
| test (scored once) | 19 | 47.4% | 16.0% | 100.0% | 0.0% |

## Known gaps

* The tens are written in two ways (dörti / dorti, sösti / süsti). Not checked by a native speaker.
* `åå` before g is [ɔː]; some speakers have [aʊ̯].
