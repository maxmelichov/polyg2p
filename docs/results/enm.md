# Middle English (`enm`)

Rule file `data/rules/enm.rules`. Variety: London English about 1400, the reading pronunciation used for Chaucer, before
the Great Vowel Shift: `name` `nˈaːmə`, `whan` `hwˈan`, `knight` `knˈixt`, final `-e` as [ə], French endings stressed
(`vertu`, `licour`, `corage`). Letters þ ð ȝ are read. Letter values compared with Wikipedia "Middle English
phonology" and checked against the dev part of enm_latn_broad.

Numbers: the Wiktionary number module for Middle English (thrittene … nyntene, thritty, eightety, nynty, thousend, milioun); the unit stands
first in 21 to 99.

## Accuracy

Gold: WikiPron `enm_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 5236 | 53.2% | 10.6% | 57.8% | 9.5% |
| test (scored once) | 1230 | 54.3% | 10.5% | 58.9% | 9.2% |

## Known gaps

* Close and open long e and o are not distinguished by the spelling (`swete` [eː], `mete` [ɛː]); guessed by context.
* o for [u] (`sone`, `comfort`) only in a few contexts and in the word list.
* g before e i in rare words: [ɡ] and [dʒ] can be confused.
* Dialects other than London (West Midland, Northern) are not modelled.

## 2026-12-23

Development words 58.0% -> **61.9%**, PER 9.4% -> 8.4% (unseen third 59.2% -> 61.6%). A third of the development words was not looked at while the rules were changed, but its score decided what was left out below; the test part was not scored again.

* Length before *ld rd rl rn* (`eː ɛː`), `ui̯` beside `ɔi̯` (written next to *n*: *noy, joynt*), `ɛu̯` beside `iu̯` (*dew, fewe*): Wikipedia "Middle English phonology" has the lengthening before *ld rd* and both pairs of diphthongs; which words have
  which is taken from the development words.
* French *o* is `u` before *n v* + vowel after the first syllable, in *-okel -ovel*, *comp- comf-*, *norice*; *-hede -rede* `ɛː`; *ey ay* + *n r l s d* with schwa; *-lte* `lteː`; *cc* before *e i* `ks`; *g* before *e i y* after *a* `dʒ`.
* No stress on a schwa (*after* was `aftˈər`); *vertu* has it on the end; *wyf lyf*, *six*, initial *i* before a vowel (*ioye*) are right.
* Tried and left out, because the unseen words lost: long *o* before *rn*, short *a* before *-ly -nes*, `sjuːn`, `bi-` for *be-*, `ɛl` for *-el*.
* Left: vowel length (71% are right without it), a final *-e* that some entries drop, close or open *e o*.
