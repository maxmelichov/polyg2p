# Middle English (`enm`)

Rule file `data/rules/enm.rules`. Variety: London English about 1400, the reading pronunciation used for Chaucer, before
the Great Vowel Shift: `name` `nˈaːmə`, `whan` `hwˈan`, `knight` `knˈixt`, final `-e` as [ə], French endings stressed
(`vertu`, `licour`, `corage`). Letters þ ð ȝ are read. Letter values and number words written from general knowledge, no source opened;
checked against the dev part of enm_latn_broad. Further reading (not consulted): *The Riverside Chaucer*; Jordan, *Handbook of Middle
English Grammar: Phonology*. Each gold word lists up to 40 readings; a word counts as right when one fits.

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
