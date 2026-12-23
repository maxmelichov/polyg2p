# Sicilian (`scn`)

Rule file `data/rules/scn.rules`: a general koine in the usual literary spelling (also that of Cademia Siciliana; *ḍḍ* or *dd*, *ç*, *x*).
Vowels `a ɛ i ɔ u`, long consonants `Cː`, `ɖː` for ḍḍ/dd, `ʈɽ ʂɽ` for tr/str, `ʐ` for initial r and rr, *c* before e, i `ʃ` between
vowels, *g* `ɣ` between vowels.

Letter values checked against the dev part of scn_latn_broad and scn_latn_narrow and against "Documento per l'Ortografia del Siciliano" (Cademia
Siciliana, 2024, in Italian): b, soft g and z between vowels are long also where written single (*adagiu* `ʤː`).

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's "Numeral Systems of the World's
Languages" (Numeralbank copy), "Sicilian"; miliuna, miliardi as in the FLORES-200 sentences.

## Score (WikiPron `scn_latn_broad` + `narrow`; espeak-ng has no Sicilian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1208 | 40.1% / 18.9% | 89.9% / 1.9% |
| test (once, 2026-12-22) | 299 | 39.1% / 19.6% | 88.0% / 2.4% |

The broad score is low because the gold has no single notation: long consonants as kk or kː, chi and ggh as c ɟ or kj ɡj, tr in five
spellings, unstressed i u as ɪ ʊ. `tools/collapse_scn.py` folds these, and s/ʃ before a consonant and ç/ʃ, which vary over the island.

## Known gaps

* *z* is always ts (*zannu, azzizzari* have dz); *dd* is always `ɖː` outside *add-, fridd-*.
* b, soft g, r and z are long at the start of a word too (same document); the word lists write them short, and so do we.
* Doubling across words (*a mmia, è bbeddu*) is read only where it is written.
* Stress is the penult without an accent; texts that leave out the accents of *màchina, ùnnici* are read wrong.
