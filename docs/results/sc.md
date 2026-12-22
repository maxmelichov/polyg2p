# Sardinian (`sc`, also `srd`, `src`, `sro`)

Rule file `data/rules/sc.rules`: the Limba Sarda Comuna spelling in a central, Logudorese-based reading; Campidanese *x* and *ç* are read
too. `ʣ` z, `ʦ` tz, `ʒ` x, `ɖː` dd, long consonants `Cː`, s between vowels `z`. e and o are written `e o` (open before a, e, o in
speech); spirants and the echo vowel after a final consonant are not written.

Letter values written from general knowledge, no description opened; checked against the dev part of srd_latn_broad and
srd_latn_narrow. Number words: Omniglot "Sardinian". Further reading (not consulted): Regione Autònoma de Sardigna, *Limba Sarda
Comuna* (2006); Jones, "Sardinian" (*The Romance Languages*, 1988).

## Score (WikiPron `srd_latn_broad` + `narrow`; espeak-ng has no Sardinian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 554 | 40.6% / 16.9% | 97.5% / 0.5% |
| test (once, 2026-12-22) | 152 | 44.7% / 16.5% | 96.1% / 0.7% |

The broad score is low because the gold writes r for the tap and s between vowels as s or z; `tools/collapse_sc.py` folds these, the
open/closed allophones, the spirants, and v/b.

## Known gaps

* One reading for all of Sardinian: Campidanese verb forms and c before e, i as `ʃ/ʒ` between vowels are not modelled.
* Assimilation of final consonants across words (*sos canes, est tuo*) is not written.
* Numbers join every part with *e*; usage varies.
