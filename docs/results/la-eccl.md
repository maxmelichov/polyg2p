# Ecclesiastical Latin (`la-eccl`)

Rule file `data/rules/la-eccl.rules`: the Roman church pronunciation (`la` stays the classical one). `ʧ ʤ` for c g before e, i, y, ae, oe,
`ʃː` sc, `ɲː` gn, `ʦi` for ti + vowel, `z` for s between vowels, long consonants `Cː`, `ɛ ɔ` for stressed e o. Vowel length is not written.

Letter values checked with Italian Wikipedia "Scrittura e pronuncia del latino" (the church pronunciation) and against the dev part of lat_latn_eccl_narrow.
The page has *mihi* with a silent h; the file has `mˈiki nˈikil`, the rule of the *Liber Usualis* (h is k in *mihi*, *nihil*; Wikipedia "Latin regional pronunciation"), as the
word list does.

Numbers: the Wiktionary number module for Latin and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Classic Latin"
(R. Wallace); milliō after UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy).

Capitals *I V X* of two letters and more are read as cardinal numbers (*Pius XII* `duˈɔdeʧim`), where a reader may say the ordinal.

## Score (WikiPron `lat_latn_eccl_narrow`; its headwords carry macrons)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 33903 | 18.4% / 13.9% | 97.9% / 0.3% |
| test (once, 2026-12-22) | 8289 | 18.7% / 13.9% | 97.8% / 0.3% |

*regina*, *eleison*, *alleluia* and the Roman numerals came after the test; the dev row is the same with them.

The gold is inflected forms, so forms of one word are in both splits. `tools/collapse_la_eccl.py` folds the length of stressed open vowels, half-voiced s, and the assimilated n and l of the gold.

Macrons decide the stress, and real church texts have none. The same words with the macrons removed (words that had one):

| split | words | lang acc | stress on the right syllable |
|---|---|---|---|
| dev | 26 575 | 93.1% | 91.1% of 22 358 |
| test (once) | 6 657 | 93.2% | 90.9% of 5 524 |

espeak-ng has only the classical voice (`la`), so there is no comparison.

## Known gaps

* Without macrons or accents the penult of *-ere* (*hábĕre* / *habēre*: some thirty common verbs are listed), *-itis, -itus, -eris* is
  read as short; proper names with a long penult (*Epaphroditus*) are wrong.
* *aë, oë* need the diaeresis, except *Israel, Michael, poeta, aer*.
* *au* keeps s after it voiced (*causa* `kˈauza`), where the gold has s.
