# Lombard (`lmo`)

Status: indicative. Rule file `data/rules/lmo.rules`: Milanese in the classical Milanese spelling (*o* `u`, *ò* `ɔ`, *oeu* `ø`, *u* `y`), long vowel before one
written final consonant, short before two, final devoicing (*noeuv* `nˈøːf`), nasal vowels for vowel + n in the coda (*pan* `pˈãː`).

Letter values written from general knowledge, no description opened; checked against the dev part of wikt_lmo. Number words: Omniglot
"Lombard", which lists another variety; the Milanese forms are from general knowledge. Further reading (not consulted): Nicoli,
*Grammatica milanese* (1983). No word list is shipped.

## Score (Wiktionary `lmo`, rows tagged Milanese, Western or Ticinese only; espeak-ng has no Lombard voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 176 | 43.8% / 18.6% | 65.3% / 9.5% |
| test (once, 2026-12-22) | 46 | 43.5% / 17.2% | 67.4% / 9.9% |

Lombard has no standard and the gold words are spelled in at least four systems (*chestj, jovedí, cjape* are New Lombard), which this file does not
read. `tools/collapse_lmo.py` folds vowel length, the nasal consonant after a nasal vowel, and notation.

## Known gaps

* Eastern Lombard, Ticinese and the unified spelling. Open or closed e without an accent. z is `t͡s`; many now say `s`.
