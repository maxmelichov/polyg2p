# Karelian (`krl`)

Rule file `data/rules/krl.rules`. Variety: Karelian Proper (North and South/Tver) in the 2007 Latin spelling, phonemic. Dentals
(l n t d s z) are soft before front vowels, long vowels and geminates are marked with `ː`. Voiced letters are read as
written, so Livvi and Ludic words are read too, but their own final vowels and stress are not modelled.
Sources: Wikipedia "Karelian language", Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron `krl_latn_broad`; no language fold. espeak-ng has no Karelian voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 522 | polyg2p | 92.9% | 1.7% | 92.9% | 1.7% |
| test (one look) | 120 | polyg2p | 94.2% | 1.5% | 94.2% | 1.5% |

Known gaps: softness before `e` varies in the gold (kate, anteliekaš hard; ne, lehmä soft); the file always writes it soft.

The header key `apostrophe = ʹ` (a word-final ’ or ' softens the consonant) was added after the test look; the word list has no such
word and the test was not scored again.
