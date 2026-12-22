# Low German (`nds`)

Rule file `data/rules/nds.rules`. Variety: Northern Low Saxon (Hamburg, Holstein, Bremen) in the Sass spelling: long `a`
ɔː (`Water` `vˈɔːtɐ`), initial `st sp sl` with [s], r after a vowel ɐ, final devoicing, schwa in `be- ge- ver-` and
in the endings. Status: indicative (263 dev words from many dialects). Letter values written from general knowledge,
no source opened; checked against the dev part of nds_latn_broad.

Numbers: the Wiktionary number module for Low German and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Low Saxon"
(R. F. Hahn).

## Accuracy

Gold: WikiPron `nds_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 263 | 45.2% | 21.9% | 66.2% | 10.6% |
| test (scored once) | 45 | 46.7% | 20.2% | 62.2% | 9.8% |

## Known gaps

* The gold mixes Northern, Westphalian, East Frisian and Plautdietsch entries; the Westphalian broken vowels
  (`iä uo üö`) are read, but nothing else of these dialects.
* Many speakers have diphthongs for `ee oo öö` (`Been` [bɛɪn]); the file writes [eː oː øː].
* One-syllable words in older spellings without a doubled vowel (`brun`, `god`) are read short.
