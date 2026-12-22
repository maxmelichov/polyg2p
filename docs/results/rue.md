# Carpathian Rusyn (`rue`)

Rule file `data/rules/rue.rules`, no lexicon. Prešov standard; Lemko and Subcarpathian letters are read too. Notation: `ɪ` и, `ɤ` ы,
`y` ӱ, `h` г, soft consonants `Cʲ`, `w` for в in the coda, final devoicing.

Source: Wikipedia "Rusyn language" (after Pugh 2009); numerals with stress from Wiktionary's list.

| WikiPron `rue_cyrl_narrow`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 87 | 94.3% | 1.1% |
| test, scored once | 20 | 85.0% | 4.1% |

Broad fold only. The gold has 107 words, so this is indicative. espeak-ng has no Rusyn voice.

Gap: the stress. It is free and mobile in most varieties and not written; the file follows an acute accent in the text and
writes the penult (the Lemko rule) otherwise. Not measured: the gold has no marks.

Scored once at commit caac75b. Changed since (dev 94.3% -> 94.3%): unit names corrected to центіметер, кілоґрам after the Rusyn Wikipedia.
