# Emilian (`egl`)

Rule file `data/rules/egl.rules`: Bolognese in the spelling of Lepri and Vitali, where the accents show the quality and length of the stressed vowel
(*à* `a`, *â* `aː`, *ä* `æ`, *å* `ʌ`, *é* `e`, *è* `ɛː`, *ê* `eː`), z is `θ`, *ż* `ð`, *ṡ* `z`, final n `ŋ`, final *nn* `n`.

*c'* and *g'* at the end of a word are `t͡ʃ`, `d͡ʒ` (*spèc'*, *dågg'*). Letter values checked with Italian Wikipedia "Lingua emiliana" (table of the
spellings) and against the dev part of wikt_egl.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Emiliano-Romagnolo" (D. Vitali, Bolognese), to 2000;
300 to 900 by the pattern of duṡänt, thousands above by that of dåu mélla; migliån as in the Emilian Wikipedia.

## Score (Wiktionary `egl`, without the rows tagged for other cities; espeak-ng has no Emilian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1849 | 92.1% / 2.2% | 95.4% / 1.5% |
| test (once, 2026-12-22) | 502 | 93.2% / 1.6% | 95.6% / 1.1% |

Both rows were measured before *c'* and *g'* at the end of a word and the words 18 and 19 were added.

`tools/collapse_egl.py` folds only `ʊ̯`/`w` in *åu*.

## Known gaps

* Parma, Modena, Reggio, Ferrara and Piacenza have other vowels and other spellings.
