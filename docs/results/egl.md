# Emilian (`egl`)

Rule file `data/rules/egl.rules`: Bolognese in the spelling of Lepri and Vitali, where the accents show the quality and length of the stressed vowel
(*à* `a`, *â* `aː`, *ä* `æ`, *å* `ʌ`, *é* `e`, *è* `ɛː`, *ê* `eː`), z is `θ`, *ż* `ð`, *ṡ* `z`, final n `ŋ`, final *nn* `n`.

Letter values written from general knowledge, no description opened; checked against the dev part of wikt_egl. Number words: Omniglot
"Emilian" and "Romagnol" (its forms are Bolognese), put into this spelling from general knowledge. Further reading (not consulted):
Lepri and Vitali, *Dizionario Bolognese-Italiano*; Canepari and Vitali, "Pronuncia e grafia del bolognese". No word list is shipped.

## Score (Wiktionary `egl`, without the rows tagged for other cities; espeak-ng has no Emilian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1849 | 92.1% / 2.2% | 95.4% / 1.5% |
| test (once, 2026-12-22) | 502 | 93.2% / 1.6% | 95.6% / 1.1% |

`tools/collapse_egl.py` folds only `ʊ̯`/`w` in *åu*.

## Known gaps

* A word-final apostrophe (*spèc'* `t͡ʃ`, *dågg'* `d͡ʒ`) is cut off before the rules see it, so the word ends in `k`, `ɡ`; inside numbers it is right.
* Parma, Modena, Reggio, Ferrara and Piacenza have other vowels and other spellings.
