# Occitan (`oc`, also `oci`)

Rule file `data/rules/oc.rules`: classical (Alibert) spelling read in the Lengadocian way: *o* `u`, *v* `b`, unstressed final *a* `ɔ`,
silent final *n* and infinitive *r*, `ct pt` as a long t, `x` and `cc` as ts. Phonemes: `b d ɡ` also where they are spirants.

Letter values and number words written from general knowledge, no source opened; checked against the dev part of oci_latn_broad and
oci_latn_narrow. Further reading (not consulted): Alibert, *Gramatica occitana* (1935). No word list is shipped.

## Score (WikiPron `oci_latn_broad` + `narrow`; espeak-ng has no Occitan voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 832 | 49.0% / 13.2% | 86.1% / 3.0% |
| test (once, 2026-12-22) | 192 | 45.8% / 12.9% | 81.2% / 4.1% |

The gold mixes Lengadocian, Provençal, Gascon and Limousin entries, and writes the final *-a* as ɔ, o or ɒ and the single r as
ɾ, r or ʁ depending on the contributor; `tools/collapse_oc.py` folds those. Provençal readings (v, final a) stay errors.

## Known gaps

* Verb forms in *-an -on -en* (*parlan, prenon*) look like nouns with a silent n and get final stress.
* Provençal, Gascon and Limousin readings are not offered; *h* of Gascon words is silent.
* Number words follow the Lengadocian standard (*setanta, ochanta, nonanta*); no public rule set to check them against.
