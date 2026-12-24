# North Frisian (Mooring) (`frr-mooring`)

Rule file `data/rules/frr-mooring.rules`, on top of `frr.rules`: the dialect of the Bökingharde on the mainland. `å åå` ɔ ɔː, `ou` ɔʊ̯, `ai` aɪ̯, r before t k p [ɐ̯],
s between vowels [z], r uvular [ʀ], `öi` œɪ̯; final b d g w keep their voice (`hood`).

Sources: "Noardfryske spraakleare" of the Fryske Akademy, chapter 1; German Wikipedia "Bökingharder Friesisch". Checked against the dev part of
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

* The scores are older than uvular r and the voiced final g; that list was not at hand for a new one. On frr_latn_narrow, which mixes the dialects, the voiced g costs 2 points of
  words (44.1% to 41.9%); the printed grammar says there is no ch there.
* The tens are written in two ways (dörti / dorti, sösti / süsti). Not checked by a native speaker.
* `åå` before g is [ɔː]; some speakers have [aʊ̯].
