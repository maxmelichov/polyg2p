# North Frisian (Mooring) (`frr-mooring`)

Rule file `data/rules/frr-mooring.rules`, on top of `frr.rules`: the dialect of the Bökingharde on the mainland. `å åå` ɔ ɔː, `ou` ɔʊ̯, `ai` aɪ̯, r before t k p [ɐ̯],
s between vowels [z]. Letter values and number words written from general knowledge, no source opened; checked against the dev part of
wikt_frr (rows of this dialect). Further reading (not consulted): Walker and Wilts, "Die nordfriesischen Mundarten" (in *Handbuch des
Friesischen*).

## Accuracy

Gold: Wiktionary `wikt_frr`, the rows tagged with this dialect only (a small set: mark as indicative), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 99 | 56.6% | 14.5% | 96.0% | 1.1% |
| test (scored once) | 19 | 47.4% | 16.0% | 100.0% | 0.0% |

## Known gaps

* `åå` before g is [ɔː]; some speakers have [aʊ̯].
* Number words were written from general knowledge; not checked by a speaker.
