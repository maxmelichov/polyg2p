# Old Spanish (`osp`)

Rule file `data/rules/osp.rules`: Castilian of the 13th to 15th centuries in the spelling of the manuscripts (u and v, i and j, ç, ss, nn, x).
Six sibilants `t͡s d͡z s z ʃ ʒ`, v and consonant u `β`, `ʎ ɲ`, f- before a vowel `h` in popular words (*fijo* `hˈiʒo`), kept before *ue, r, l*.

Sources: Spanish Wikipedia "Español medieval" (sibilants and v with their letters); checked against the dev part of osp_latn_broad.

Numbers: the Wiktionary entries (diez, onze, veynte, ochenta, mil) and the etymologies of the Spanish numerals there
(quinze, doze, treze, catorze, mill; Spanish Wiktionary: setenta, cinquaenta), cuento 10⁶ (obsolete Spanish); texts of
the Spanish Wikisource: dozientos and trezientos (Nebrija; Fuero de Peñafiel), sieteçientos et sessenta et tres (Crónica
del moro Rasis), mill e cuatroçientos e diez e siete (Los doce trabajos de Hércules). 500, 600, 800, 900 by the same
pattern. Zero is read *nada*, "nothing": no Old Spanish word for the figure was found.

## Score (WikiPron `osp_latn_broad`; espeak-ng has no Old Spanish voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 522 | 82.2% / 3.0% | 93.9% / 1.1% |
| test (once, 2026-12-22) | 145 | 79.3% / 3.6% | 91.0% / 1.7% |

The gold has no stress marks: stress follows the Modern Spanish rule and is not scored. `tools/collapse_osp.py` folds the notation of the glides and
the automatic `ŋ`.

## Known gaps

* Unwritten stress: preterites (*canto, murio*), antepenults (*libera*) and nouns in -on (*varon, ladron*) get the default, only -çon, -zon and -sion are read with final stress; -ia is read as hiatus (*auia*) except *-oria, -cia, -esia*.
* Learned words with f- (*falso, fama*) differ from popular ones only by a list; b between vowels is `b` (the gold is divided).

2026-12-23: *cinquenta, çinquenta* have `kw` (from *çinquaenta*); an order error had made it k.
