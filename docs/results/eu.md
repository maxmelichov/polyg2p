# Basque (`eu`, also `eus`, `baq`)

Rule file `data/rules/eu.rules`: standard Basque (batua) in the southern pronunciation (h silent, equal vowels around it
contracted: *zahar* `s̻ar`; the h of *dihoa, zihoazen* is `x`). `s̺` apical (s), `s̻` laminal (z), `ʦ̺ ʦ̻ ʧ` (ts tz tx), `c ɟ`
(tt dd), `ɲ ʎ` also for in/il between vowels, trill `r` against tap `ɾ`.

Letter values written from general knowledge, no source opened; checked against the dev part of eus_latn_broad and
eus_latn_narrow.

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy), the Wiktionary number module and Chan's "Numeral
Systems of the World's Languages" (Numeralbank copy), "Basque".

## Score (WikiPron `eus_latn_broad` + `narrow`, `tools/eval_rules.py`)

| split | words | broad acc / PER | lang acc / PER | espeak-ng `eu` broad | lang |
|---|---|---|---|---|---|
| dev | 9 688 | 96.0% / 0.5% | 99.0% / 0.2% | 56.2% / 5.9% | 57.3% / 5.7% |
| test (once, 2026-12-22) | 2 334 | 95.2% / 0.6% | 98.6% / 0.2% | 52.7% / 6.2% | 53.7% / 6.0% |

Much of espeak's distance is notation (it writes `β ð ɣ ɪ ʊ`). With those folded too it has 79.8% / 2.5% on dev.
`tools/collapse_eu.py` folds the place of n before a velar and tap/trill after a stop, neither of which is contrastive.
Most of the gold is inflected verb forms, so the score says little about loans.

## Known gaps

* Stress: second syllable throughout (the common standard pattern). Loans and some stems with initial stress (*basoa,
  leku*) are not marked in the spelling; the gold has no stress.
* Loans in foreign spelling (*collage, squash, skater*) are read with Basque letter values.
* Numbers with a case ending (*2024ko*) are read as two words, number and ending.
* A percent sign after the number is read after it (`25%`: *hogeita bost ehuneko*); written `%25` it is read in the Basque order.
