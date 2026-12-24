# Votic (`vot`)

Rule file `data/rules/vot.rules`. Variety: Luuditsa (Lower Luga) Votic in the Latin spelling of Markus & Rozhanskiy; `c`
and `tš` of other spellings are read like `č`. Notation: the reading is allophonic: soft consonants before front vowels,
dark `ɫ`, `ʝ` for j, final `õ`/`e` reduced to `ə`, final `z d g b` lenis (`z̥`), as before a pause.
Sources: Wikipedia "Votic language", Wiktionary number list (number words), Chan, Numeral Systems.
Gold: WikiPron `vot_latn_narrow`; no language fold is used. espeak-ng has no Votic voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 2277 | polyg2p | 93.8% | 1.4% | 93.8% | 1.4% |
| test (one look) | 555 | polyg2p | 94.8% | 1.1% | 94.8% | 1.1% |

`ď ť ń ś` of other texts are the soft consonants (`vaďďa` ˈvɑdʲːɑ); added after the test, the dev row is the same with them.

## Known gaps

Final õ/e that is not reduced (genitives and plurals from older *-en, *-et) is not visible in the spelling;
compounds are not split; 200, 2000 and larger numbers follow the pattern of the related languages and need a check.
