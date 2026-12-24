# Walloon (`wa`, also `wln`)

Rule file `data/rules/wa.rules`: the common spelling (*rifondou walon*) in a central reading: *xh sh* `ʃ`, *jh* `ʒ`, *sch* `sk`, *å* `ɔː`,
*ea* `ja`, *oe* `wɛ`, *én* `ẽ`, *ô* `õ`; final consonants are silent or, before a mute -e, voiceless.

Sources: Wikipedia "Walloon language" (phonology) and "Walloon orthography"; Wiktionary (number words, common spelling),
E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), Walloon Wikipedia (meye, miyon).
From 1,000,000,000 on the digits are read. No word list is shipped.

## Score (WikiPron `wln_latn_broad`; espeak-ng has no Walloon voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1878 | 83.9% / 3.8% | 85.5% / 3.4% |
| test (once, 2026-12-22) | 474 | 80.0% / 4.5% | 82.1% / 4.0% |

`tools/collapse_wa.py` folds only the final `ç χ` of the south with `ʃ`.

## Known gaps

* The length of i, u, ou is not written and the gold varies (*Astire* `iʀ`, *Pire* `iːʀ`).
* *ô* is `õ` or `oː` by the word; *-er* is `e` (infinitives), so names in *-er* (*Djer*) are wrong.
* Liaison and the voiced form of a final consonant before a vowel are not written. Texts in the Feller spelling are not read.

2026-12-23: *in* before *w* is `ɛ̃` (*linwe, linwince*), but not in *finwès*. Development 85.3% -> 85.5%.
