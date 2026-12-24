# Ge'ez (`gez`)

Rule file `data/rules/gez.rules`, generated letter table plus syllable rules; no change to the engine was needed. Reading: the old
consonants that the Tigrinya-speaking churches keep (`ħ ʕ x`), the merged sibilants of the church (`ሠ` s, `ፀ` sʼ), first order
`ɐ`, fourth `a`. Whether a sixth-order letter has `ɨ` follows from the syllables. Ethiopic numerals (`፳፭`, `፲፱፻፹፬`) are read sign by sign,
which is how they are said; other numbers are read up to 9,999,999,999. Letter values checked against the sound table of
Wikipedia "Geʽez".

Gold: the romanized headwords of the kaikki.org extract (504 words, scholars' transcription with `ə` written), turned into IPA letter by
letter, so it measures the placement of `ɨ`, not the sound values.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 406 | 92.4% / 1.7% | 95.6% / 1.0% |
| **test** (one look) | 94 | 91.5% / 1.9% | **94.7% / 1.3%** |

`lang` folds long consonants, which fidel does not write. Stress is not measured: last syllable, but the one before it in words that end in ɐ
or begin with ይ, after the church reading described in Wikipedia "Geʽez"; other accounts differ, and verb forms such as ቀተለት are read like nouns. No espeak voice.

Numbers: the Wiktionary number module and the Wiktionary entries (አሐዱ, ክልኤቱ … ዐሠርቱ, ዕሥራ, ስሳ 60, ምእት 100); thousands as tens of hundreds, as
in the numeral signs ፲፻. From 10,000 on with እልፍ `ʔˈɨlf` (100,000 ዐሠርቱ እልፍ,
1,000,000 ምእት እልፍ), 1,100 as eleven hundreds: A. Dillmann, Ethiopic Grammar (1907), §158.

