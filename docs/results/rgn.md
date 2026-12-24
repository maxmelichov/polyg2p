# Romagnol (`rgn`)

Status: indicative. Rule file `data/rules/rgn.rules`: the central type (Ravenna, Forlì), whose spelling writes the stressed vowel (*é* `eː`, *ê* `eə`,
*ë* `ɛː`, *è* `ɛ`, *à* `aɐ`, *ân* `ɤɤ̃`), unstressed a `ɐ`, z `θ`, *ẓ* `ð`; n is lost after a stressed vowel before a consonant (*cuntént* `kuntˈeːt`).

Letter values checked with Italian Wikipedia "Lingua romagnola" (spellings of the stressed vowels, consonants, letter names) and against the dev part of
wikt_rgn. *c'* and *g'* at the end of a word are `t͡ʃ`, `d͡ʒ` (*spèc'*).
No word list is shipped.

## Score (Wiktionary `rgn`, rows tagged Central, Ravenna, Forlì or Faenza; espeak-ng has no Romagnol voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 414 | 75.8% / 5.2% | 88.4% / 3.0% |
| test (once, 2026-12-22) | 102 | 75.5% / 5.3% | 82.4% / 4.1% |

Both rows were measured before *c'* and *g'* at the end of a word were read.

Most of the gold is by one contributor and follows the spelling closely. `tools/collapse_rgn.py` folds glides and doubled letters.

## Known gaps

* Numbers are read in Italian (our choice, no source for the language says so): no reliable list of the central number words was found (the "Romagnol" page of Omniglot gives Bolognese forms).
* Rimini, San Marino and Sarsina have other vowels.
