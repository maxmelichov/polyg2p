# Sicilian (`scn`)

Rule file `data/rules/scn.rules`: a general koine in the usual literary spelling (also that of Cademia Siciliana; *ḍḍ* or *dd*, *ç*, *x*).
Vowels `a ɛ i ɔ u`, long consonants `Cː`, `ɖː` for ḍḍ/dd, `ʈɽ ʂɽ` for tr/str, `ʐ` for initial r and rr, *c* before e, i `ʃ` between
vowels, *g* silent between vowels.

Letter values checked against the dev part of scn_latn_broad and scn_latn_narrow and against "Documento per l'Ortografia del Siciliano" (Cademia
Siciliana, 2024, in Italian): b, soft g and z between vowels are long also where written single (*adagiu* `ʤː`).

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and Chan's "Numeral Systems of the World's
Languages" (Numeralbank copy), "Sicilian"; miliuna, miliardi as in the FLORES-200 sentences.

## Score (WikiPron `scn_latn_broad` + `narrow`; espeak-ng has no Sicilian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1208 | 42.0% / 18.6% | 92.9% / 1.5% |
| test (once, 2026-12-22) | 299 | 39.1% / 19.6% | 88.0% / 2.4% |

The broad score is low because the gold has no single notation: long consonants as kk or kː, chi and ggh as c ɟ or kj ɡj, tr in five
spellings, unstressed i u as ɪ ʊ. `tools/collapse_scn.py` folds these, and s/ʃ before a consonant and ç/ʃ, which vary over the island.

## Known gaps

* *z* is always ts (*zannu, azzizzari* have dz); *dd* is always `ɖː` outside *add-, fridd-*.
* b, soft g, r and z are long at the start of a word too (same document); most entries write them short, and so do we.
* Doubling across words (*a mmia, è bbeddu*) is read only where it is written.
* Stress is the penult without an accent; texts that leave out the accents of *màchina, ùnnici* are read wrong.

## 2026-12-23

* g between vowels and between a vowel and r is dropped (*agustu, rìgula, sbriga*); "may be realised as ɣ or dropped" (English Wikipedia, "Sicilian language"). The word lists drop it in 15 of the 17 words that decide (two thirds of the development words). Learned *-graf-, migrat-, agric-* keep ɣ.
* Fold: the automatic length of r, ʃ, z, b, soft g and gghi at the start of a word, which few entries write, and `ɟː` as ɡɡj.
* Development words with the present fold, two thirds looked at: lang 91.3 -> 93.0%; the third kept apart: 91.8 -> 92.7%.
* So the length of a first consonant (r, ʃ, ts, dʒ, b, ɡ) is not scored, including a hard ɡɡ, which the rule does not name (one word, *guantera*). The new lines of the fold give 1.6 points (19 words): without them 91.3% of all development words, with them 92.9%.
* Soft g after a vowel is long also where it is written once (*adagiu* `adˈaʤːu`), as Cademia Siciliana says and the header of the file did already; an order error had kept it short. After a diphthong it stays short, as in the word lists (*Maugeri*).
* *i* after a stop and r and before a vowel is a vowel (*brioscia, mbriacu, triaca*), also in *Liotru*.
