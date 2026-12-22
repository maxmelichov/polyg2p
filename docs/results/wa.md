# Walloon (`wa`, also `wln`)

Rule file `data/rules/wa.rules`: the common spelling (*rifondou walon*) in a central reading: *xh sh* `ʃ`, *jh* `ʒ`, *sch* `sk`, *å* `ɔː`,
*ea* `ja`, *oe* `wɛ`, *én* `ẽ`, *ô* `õ`; final consonants are silent or, before a mute -e, voiceless.

Sources: rifondou.walon.org; Mahin (ed.), *Ene bauke po tos les walons*; Wikipedia "Walloon language", "Walloon orthography"; Omniglot for the
number words. No word list is shipped.

## Score (WikiPron `wln_latn_broad`; espeak-ng has no Walloon voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1878 | 83.7% / 3.9% | 85.3% / 3.5% |
| test (once, 2026-12-22) | 474 | 80.0% / 4.5% | 82.1% / 4.0% |

`tools/collapse_wa.py` folds only the final `ç χ` of the south with `ʃ`.

## Known gaps

* The length of i, u, ou is not written and the gold varies (*Astire* `iʀ`, *Pire* `iːʀ`).
* *ô* is `õ` or `oː` by the word; *-er* is `e` (infinitives), so names in *-er* (*Djer*) are wrong.
* Liaison and the voiced form of a final consonant before a vowel are not written. Texts in the Feller spelling are not read.
