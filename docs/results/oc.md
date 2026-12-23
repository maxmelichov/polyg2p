# Occitan (`oc`, also `oci`)

Rule file `data/rules/oc.rules`: classical (Alibert) spelling read in the Lengadocian way: *o* `u`, *v* `b`, unstressed final *a* `ɔ`,
silent final *n* and infinitive *r*, `ct pt` as a long t, `x` and `cc` as ts. Phonemes: `b d ɡ` also where they are spirants.

Letter values written from general knowledge, no source opened; checked against the dev part of oci_latn_broad and
oci_latn_narrow.

Numbers: the Wiktionary translations of the English number words (0 to 20, the tens, cent, mila, milion, miliard) and Chan's "Numeral
Systems of the World's Languages" (Numeralbank copy), "Languedocien"; vint e cinc, trenta-sèt, miliards as in the FLORES-200 sentences and
in Tatoeba.

Verbs: *-avan* `ˈabɔn`, *-ián* `jˈɔn`, *-àn* `ˈan`, *-isson* `ˈisun` with the n said and the stress of the paradigms in Wikipedia
"Occitan conjugation", column Lengadocian (*parlavan* paɾˈlaβɔn, *parlarián* paɾlaˈɾjɔn, *bastisson* basˈtisun). *qu'* before a
vowel is `k`. Letter names for acronyms: Wikipedia "Occitan alphabet". Roman numerals of two letters and more are numbers.

## Score (WikiPron `oci_latn_broad` + `narrow`; espeak-ng has no Occitan voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 832 | 49.0% / 13.1% | 86.1% / 2.9% |
| test (once, 2026-12-22) | 192 | 45.8% / 12.9% | 81.2% / 4.1% |

The gold mixes Lengadocian, Provençal, Gascon and Limousin entries, and writes the final *-a* as ɔ, o or ɒ and the single r as
ɾ, r or ʁ depending on the contributor; `tools/collapse_oc.py` folds those. Provençal readings (v, final a) stay errors.

## Known gaps

* Provençal, Gascon and Limousin readings are not offered; *h* of Gascon words is silent.
* Number words follow the Lengadocian standard (*setanta, ochanta, nonanta*); no public rule set to check them against.

## 2026-12-23

- `tavan` (horsefly) has a silent n and final stress, `tabˈa`; it is no verb form in -avan.
* The endings *-an -on -en* of verbs are unstressed with n said (*parlan* `pˈaɾlɔn`, *dison*); nouns and adjectives in *-an -on -en* keep final stress. Source: Occitan
  Wikipedia, "Prononciacion de l'occitan" (accent rule b, *-an* atòna [ɔn]); which endings are verbs was checked on Loflòc (CC BY 4.0). Dev 49.0 / 13.1 -> 48.9% / 13.2% broad, 86.1% / 2.9% unchanged.
