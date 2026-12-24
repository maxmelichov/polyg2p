# Basque (`eu`, also `eus`, `baq`)

Rule file `data/rules/eu.rules`: standard Basque (batua) in the southern pronunciation (h silent, equal vowels around it
contracted: *zahar* `s̻ar`; the h of *dihoa, zihoazen* is `x`). `s̺` apical (s), `s̻` laminal (z), `ʦ̺ ʦ̻ ʧ` (ts tz tx), `c ɟ`
(tt dd), `ɲ ʎ` also for in/il between vowels, trill `r` against tap `ɾ`.

Sources: Spanish Wikipedia "Euskera" (letters, diphthongs, accent); J. I. Hualde, "Euskararen azentuerak" (1997; accent of the standard language). Checked against the dev part of eus_latn_broad and eus_latn_narrow.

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

* Stress: second syllable (the common standard pattern), `ai ei oi ui au eu` counted as one syllable; the first in words of two syllables that end in a vowel
  or in *-ak* (*mendi, lurra, lurrak*), as speakers of the standard language say them (Hualde 1997), and in about thirty stems with their case forms (*seme, kale, liburu, denbora*).
  Hualde describes young speakers of the standard language who have no marked words at all; the marked stems here follow the western pattern, after the lists of the
  Spanish Wikipedia and of a course handout ("Ahoskera", unsigned, https://docs.google.com/document/d/17QO0VDyx2eu55K3XOR-B8oNn1f0lS5TzF1W9WhtSIO4). Other marked stems (*basoa*) and loans are not known. The weaker second accent on the last syllable is not written. Many dialects differ; the gold has no stress.
* *ez* before a verb changes its first sound (*ez da* [es̻ta]); words are read one by one here.
* Loans in foreign spelling (*collage, squash, skater*) are read with Basque letter values.
* Numbers with a case ending (*2024ko*) are read as two words, number and ending.
* A percent sign after the number is read after it (`25%`: *hogeita bost ehuneko*); written `%25` it is read in the Basque order.
