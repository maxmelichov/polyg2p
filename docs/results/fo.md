# Faroese (`fo`, also `fao`)

Rule file `data/rules/fo.rules`, status *indicative*: Faroese has no spoken standard and the gold is small and mixed.

## Variety and notation

Tórshavn and the central islands, with full endings (`-ur` `ʊɹ`, `-ir` `ɪɹ`). Every stressed vowel letter has a long and a
short sound (*a* `ɛaː`/`a`, *á* `ɔaː`/`ɔ`, *ó* `ɔuː`/`œ`, *ú* `ʉuː`/`ʏ`, *í ý* `ʊiː`/`ʊi`, *ei* `aiː`/`ai`, *ey* `ɛiː`/`ɛ`); the
consonants after it decide. *ð g* between vowels are `j w v` or silent, *ógv úgv* `ɛkv ɪkv`, *ggj* `tʃː`, *ll* `tl`, *rn* `tn`, *hv*
`kʰv`; *b d g* are `p t k`, *p t k* are aspirated at the beginning, *pp tt kk* `ʰpː ʰtː ʰkː`; `l̥ m̥ n̥ ɹ̥` before *p t k*.
The boundary of a compound is found from short lists of frequent second members and prefixes, written for this file.

Sources: Wikipedia "Faroese orthography", "Faroese phonology". Numbers: G. O. Hansson in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), with the units
first (*ein og tjúgu*, said there to be the more common order); Wiktionary; Faroese Wikipedia (*milliónir*, *milliardir*). CLDR's Faroese rules
put the ten first and were not used.

## Accuracy (2026-12-22), WikiPron `fao_latn_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds notation (`tools/collapse_fo.py`: `ɑ` = `a`, the r letters, the
voiceless ring, tense or lax letter of the same vowel).

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 2 320 | 54.8% / 12.6% | 64.1% / 9.4% |
| **test** | 637 | 53.8% / 12.4% | **64.5% / 9.3%** |

espeak-ng lists a `fo` voice, but the packaged data (espeakng-loader) has no Faroese dictionary, so it was not measured.

## Known gaps

* *Føroyar* and *Føroya* have their own entries since the test look (dev unchanged; test not scored again).
* Compounds whose parts are not in the lists lose the long vowel of *a i u* in the second part (*búskapur*, *biltúrur*).
* Loans keep the native rules: stress on the first syllable, *a* `ɛaː` (*kanin, japanskur*).
* The glide between *a* and *a* (*baða, dagar*) is not written; many speakers have `j` or `v`.

## 2026-12-23

Development words 64.1% -> **65.8%**, PER 9.4% -> 8.7% (unseen third 64.9% -> 65.7%). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* Long vowels: *á í ó ú ý æ ø* and the diphthongs also at the end of a second member and before a vowel (*forhúð, nútíð, fornsøga*); more second members (`staður skapur skurð hug lit`); *for-* short.
* `ʰ` also before a final *p t k* after *a á æ e o ø* (*hvat*): 16 of 21 development words.
* From Wikipedia "Faroese orthography" and "Faroese phonology": *g* silent in *-igt -ligt -ugt*; *skt* is `st` in longer words, `kst` in words of one syllable (*týskt*), `ʂt` in *norskt*; `tt` in
  *lyfta*; `ʃ` for *s* after *í ý ei oy* before *k l p* (*pískari*).
* The number one (*ein, eitt*) has its stress; the article, written the same, has none.
* What is left: if neither `ʰ` nor length is counted, 79% are right. Both are written differently for the same environment (*kr-* with and without breath 11 : 10, *-leiki* with `tʃ` or `tʃʰ` 8 : 8).
  The glide in *baða, dagar* is `j` in the seen words and not in the unseen ones; the sources have none, so none is written.
