# Interlingua (`ia`)

Rule file `data/rules/ia.rules` with a few French and irregular words. `c` before e i y and `t` before i + vowel `ts`, `ch` `k`, `g`
always `ɡ` but `ʒ` in -age, single consonants for double ones, `j w` for i u before a vowel. Stress on the vowel before the last
consonant, with the learned endings (-ica, -ide, -ula, -le ...) and `-ía` in -logia, -graphia, -metria.

Source: Wikipedia "Interlingua" (after Gode and Blair's grammar).

WikiPron `ina_latn_broad`; "lang" folds the choices the grammar leaves open (`tools/collapse_ia.py`: ts/s, s/z between vowels,
double consonants, r/ɾ, ʒ/dʒ, i u as glides, silent h).

| | n | polyg2p broad / lang | PER | espeak-ng `ia` broad / lang | PER |
|---|---|---|---|---|---|
| dev (2026-12-22) | 357 | 80.7% / 97.5% | 3.4% / 0.6% | 69.7% / 86.8% | 4.8% / 2.0% |
| test, scored once | 86 | 81.4% / 95.3% | 3.5% / 1.1% | 72.1% / 86.0% | 4.9% / 2.5% |

The gold has no stress. Proparoxytones outside the endings above (numero, ultime) follow the general rule, which the source allows.

Scored once at commit 29a3e68. Changed since (dev 97.5% -> 97.5%): the stress of the future -ra and conditional -rea (Wikipedia
"Interlingua grammar"), of plurals (errores, homines) and of words with a diphthong (autos); `k` in perque and esque like the
source's anque, proque ("terms derived from" que); `ʒ` in orange (named there); an unsourced word for `@` removed. usque and alique keep
`kw`: they are not derived from que and no source was found.
