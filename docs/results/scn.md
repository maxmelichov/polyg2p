# Sicilian (`scn`)

Rule file `data/rules/scn.rules`: a general koine in the usual literary spelling (also that of Cademia Siciliana; *ḍḍ* or *dd*, *ç*, *x*).
Vowels `a ɛ i ɔ u`, long consonants `Cː`, `ɖː` for ḍḍ/dd, `ʈɽ ʂɽ` for tr/str, `ʐ` for initial r and rr, *c* before e, i `ʃ` between
vowels, *g* `ɣ` between vowels.

Letter values written from general knowledge, no description opened; checked against the dev part of scn_latn_broad and
scn_latn_narrow. Number words: Omniglot "Sicilian". Further reading (not consulted): Cademia Siciliana, *Orthography proposal* (2017);
*The Oxford Guide to the Romance Languages*. No word list is shipped.

## Score (WikiPron `scn_latn_broad` + `narrow`; espeak-ng has no Sicilian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1208 | 40.1% / 18.9% | 89.9% / 1.9% |
| test (once, 2026-12-22) | 299 | 39.1% / 19.6% | 88.0% / 2.4% |

The broad score is low because the gold has no single notation: long consonants as kk or kː, chi and ggh as c ɟ or kj ɡj, tr in five
spellings, unstressed i u as ɪ ʊ. `tools/collapse_scn.py` folds these, and s/ʃ before a consonant and ç/ʃ, which vary over the island.

## Known gaps

* *z* is always ts (*zannu, azzizzari* have dz); *dd* is always `ɖː` outside *add-, fridd-*.
* Doubling across words (*a mmia, è bbeddu*) is read only where it is written.
* Stress is the penult without an accent; texts that leave out the accents of *màchina, ùnnici* are read wrong.
