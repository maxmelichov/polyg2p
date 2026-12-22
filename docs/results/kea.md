# Cape Verdean Creole (`kea`)

Status: indicative (17 words of gold). Rule file `data/rules/kea.rules`: Santiago, in the official alphabet ALUPEC: *tx* `ʧ`, *dj* `ʤ`, *x* `ʃ`, *j* `ʒ`,
nasal vowels for vowel + n in the coda, *é ó* open, a without stress `ɐ`.

Sources: Wikipedia "Cape Verdean Creole" (the passages on ALUPEC, stress and nasals). The rest is from general
knowledge, checked against the dev part of wikt_kea.

Numbers: dos, tres, sais, onzi, treizi, vinti, the tens, sen, duzentus, trezentus, kuátusentus, kinhentus, mil, milion from the Wiktionary
category "Kabuverdianu numerals", here with the accent of ALUPEC; sais, katorzi, kinzi, dizoitu, sinkuénta, três mil, milhon also in the
FLORES-200 sentences. 17, 19 and 600 to 900 follow the pattern of the others; i between tens and units and after the hundreds is not in
these sources.

## Score (Wiktionary `kea`; espeak-ng has no voice for it)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 13 | 53.8% / 9.2% | 84.6% / 2.3% |
| test (once, 2026-12-22) | 4 | 50.0% / 10.0% | 75.0% / 3.3% |

`tools/collapse_kea.py` folds notation (reduced a, nasal consonant after a nasal vowel, r, glides). With so few words this is a check, not a score.

## Known gaps

* The link word i in 21 to 99 and after hundreds has no source yet. Not checked by a native speaker.
* Verbs of two syllables are read with the stress on the first one, the Santiago present; dictionaries and the northern islands stress the last.
* São Vicente and the other Barlavento islands drop most unstressed vowels. The Portuguese-style spelling is not read.
