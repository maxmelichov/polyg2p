# Venetian (`vec`)

Rule file `data/rules/vec.rules`: central and lagoon speech, spelled with *x* or *z* for `z` and *ł* for the weak l, which is silent beside e, i and
a short non-syllabic e elsewhere (written `e`). *ç, s, ss* are `s`, coda n is `ŋ` (*vento* `vˈɛŋto`), there are no long consonants.

Sources: Wikipedia "Venetian language" (phonology); CLDR rbnf vec (Unicode licence) and Omniglot for the number words.
No word list is shipped.

Numbers: Unicode CLDR (common/rbnf/vec.xml) and UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy); mijoni as in
the FLORES-200 sentences.

## Score (WikiPron `vec_latn_broad` + Wiktionary `vec`; espeak-ng has no Venetian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 173 | 61.3% / 9.8% | 80.3% / 4.6% |
| test (once, 2026-12-22) | 32 | 50.0% / 10.3% | 68.8% / 5.9% |

`tools/collapse_vec.py` folds the notation of coda n, r and the glides.

## Known gaps

* Open or closed stressed e, o follows a few contexts when no accent is written.
* Participles in *-io* without accent (*dormio*) are stressed on the root. In the older spelling *s* between vowels is `z` and *z* is `d͡z`; not read so.
* The `θ ð` of the north and the full l of Verona are not modelled.
