# Kazakh in Latin and Arabic letters (`kk-latn`, `kk-arab`)

Both files respell the word in Cyrillic, and `kk` reads it with its numbers. `kk-latn` is the alphabet of April 2021; the acute letters
of 2018 are read too. `kk-arab` is the Arabic alphabet used in China, with the hamza rule.

**Score.** Reference: Wiktionary's transcriptions of the word in the main script (evaluation only). Words with sha256 % 5 = 0 were kept
apart and scored once (2026-12-22): **58.4%** of 322 words, 11.2% phone errors (without the folds of `tools/collapse_kk_latn.py`: 5.6%). On
the other 1302 (development part): 54.5%. The Latin spellings were made from the Cyrillic ones by the letter table of 2021. The reference is
narrow and has many loans with a Russian reading; on the same words the Cyrillic file reaches 55.0% on the development part, so the loss
through the script is half a point.

Checked 2026-12-22 by giving both files the 10,649 different words of the Tatoeba sentences, converted from Cyrillic by the published letter
tables, and comparing the reading with that of `kk`. The rules were tuned on these words, so this is a development figure:

| file | words | same reading as `kk` |
|---|---|---|
| `kk-latn` | converted, 10,649 | 98.4% |
| `kk-arab` | converted, 10,649 | 94.5% |
| `kk-arab` | Wiktionary's Arabic spellings, 96 | 85 of 96 |

What the scripts do not show: Latin e is also э (эксперт is read with `je`), i is и and й, ia is ия and иа. Arabic ا stands for ә too when a word
has ە گ ك; the file takes ә in the first syllable before a front one (سالەم `sælˈem`), which is wrong in loans (گازەت газет, كاتەگوريا).
