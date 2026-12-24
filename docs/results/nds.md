# Low German (`nds`)

Rule file `data/rules/nds.rules`. Variety: Northern Low Saxon (Hamburg, Holstein, Bremen) in the Sass spelling: long `a`
ɔː (`Water` `vˈɔːtɐ`), initial `st sp sl` with [s], r after a vowel ɐ, final devoicing, schwa in `be- ge- ver-` and
in the endings. Status: indicative (263 dev words from many dialects). Letter values checked
against the dev part of nds_latn_broad; the long and short vowels follow SASS Schreibregeln, Hochdeutsche Langfassung §§ 4-9 (sass-platt.de/lexicon/schreibregeln):
the words with a long vowel written once (`blot dal gor los mal ok us ut her all`), `or` at the end [oːɐ] (`gor`, `Johr`), one long front a in `Kark, Farv,
arbeiden`, stress on a final `-ee` (`Snackeree`).

Numbers: the Wiktionary number module for Low German and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Low Saxon"
(R. F. Hahn).

## Accuracy

Gold: WikiPron `nds_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 263 | 45.2% | 22.0% | 65.8% | 10.7% |
| test (scored once) | 45 | 46.7% | 20.2% | 62.2% | 9.8% |

The dev score was 66.2% (PER 10.6%) with [ɔːɐ] in `wor`; the SASS rules give [oː] there.

## Known gaps

* The gold mixes Northern, Westphalian, East Frisian and Plautdietsch entries; the Westphalian broken vowels
  (`iä uo üö`) are read, but nothing else of these dialects.
* Many speakers have diphthongs for `ee oo öö` (`Been` [bɛɪn]); the file writes [eː oː øː].
* One-syllable words in older spellings without a doubled vowel (`brun`, `god`) are read short.

## 2026-12-23

Development words 65.8% -> **67.7%**, PER 10.7% -> 10.1% (unseen part, 74 words: 60.8% -> 63.5%). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* *iä uo* are written `i̯ɛ u̯ɔ` (were `ɪ̯ɛ ʊ̯ɔ`: a change of notation); *rh* is `r` only at the beginning, so *Vörhamer* keeps its `h`.
* Tried and left out: a long vowel in *brun, grön, gris, grag, blag*. Six seen words have it, but the same shape is short in *Dag, weg, mit*.
