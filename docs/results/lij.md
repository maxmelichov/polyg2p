# Ligurian (`lij`)

Rule file `data/rules/lij.rules`: Genoese in the *grafia ofiçiâ*, with the older *sc-c, nn-* also read. `u` o, `y` u, `ø` eu, `ɛː` æ, `ʒ` x,
`s` ç, `ŋ` for n and m before a consonant and at the end and for ñ; long vowels where the spelling marks them.

Sources: Wikipedia "Ligurian language" (orthography and phonology tables, after Toso 1997). No word list is shipped.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Ligurian" (Sivero), and the Wiktionary entries (ùnze,
trézze, chìnze, dîsètte), in the grafia ofiçiâ; 2000 is doemîa (Chan doemila, doemia in the Ligurian Wikipedia),
milioìn, miliardi as in the FLORES-200 sentences.

## Score (WikiPron `lij_latn_broad`; espeak-ng has no Ligurian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 668 | 70.5% / 7.9% | 95.8% / 0.9% |
| test (once, 2026-12-22) | 149 | 64.4% / 9.4% | 87.9% / 2.7% |

`tools/collapse_lij.py` folds consonant length, which is automatic after a short stressed vowel and written by part of the gold only.

## Known gaps

* Long vowels that the spelling does not mark are short, except before *x* in the last syllable but one (*bixo, voxe*; "a parma. Regole di lettura", Le Mani 1996). The same page has them long before *r* too; the word list does not (*América*), so r is left.
* Texts in the Toso or Cornice spelling with fewer accents get the stress of the ofiçiâ rules.

## 2026-12-23

* No rule changed. The fold now takes n and ŋ before a consonant as one: the sound is ŋ there by rule, and 10 development words write n.
