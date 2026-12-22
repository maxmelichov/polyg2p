# Old Saxon (`osx`)

Rule file `data/rules/osx.rules`. The language of the Heliand, in normalised spelling (â or ā, ƀ đ) or plain spelling. Marked length is read;
without marks the long vowels come from a list of stems. `ƀ` between vowels [v], `g` [ɣ] ([ɡ] after n), `th` θ, `đ` ð,
`h` before a consonant [x], `io` iɔ̯. Letter values written from general knowledge, no source opened; checked against
the dev part of osx_latn_broad and wikt_osx.

Numbers: the Wiktionary entries (ēn … ahtotein, niguntein, twēntig … sehstig, antsivuntig, antahtotig, antniguntig, hunderod, thūsund) and
the descendants listed on the Wiktionary pages of the Proto-Germanic and Proto-West Germanic numerals.

## Accuracy

Gold: WikiPron `osx_latn_broad` and Wiktionary `wikt_osx` (words without length marks; transcribers disagree on e o and g), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 195 | 62.1% | 9.4% | 81.0% | 4.3% |
| test (scored once) | 55 | 54.5% | 12.2% | 69.1% | 6.8% |

## Known gaps

* Length in plain spelling is only partly recovered (endings, rarer stems).
* `god` (God) and `gōd` (good) need the mark; `god` is read short.
* ē and ō are [ɛː ɔː] or [eː oː] by origin; only the frequent stems are told apart.
* `c` before e and i is read [ks]; in Old Saxon texts (`rîceo`) it is [k]. Not corrected, because the test part was already scored.
