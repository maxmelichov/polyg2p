# Kazakh in Latin and Arabic letters (`kk-latn`, `kk-arab`)

Both files respell the word in Cyrillic, and `kk` reads it with its numbers. `kk-latn` is the alphabet of April 2021; the acute letters
of 2018 (with i for і, ı for и й, u for ұ) and the apostrophes of 2017 are read too, in words that show them. `kk-arab` is the Arabic alphabet used in China, with the hamza rule.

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

What the scripts do not show: Latin e is also э, i is и and й, ia is ия and иа. Arabic ا stands for ә too when a word
has ە گ ك; the file takes ә in the first syllable before a front one (سالەم `sælˈem`), which is wrong in loans (گازەت газет, كاتەگوريا).

2026-12-23. і after и й у is no longer taken for the ı of 2018 (`keiın` кейін kejˈɪn, `täuır`); iu after a consonant is ю in loans (`absoliut`, `liuks`), иу before m s
(`terrarium`), ию only in words like `qiu`; ia is иа inside a word (`material`), я after l; e is э in the shapes that only loans have (`eks-`, `elektr-`, `energ-`, `ekon-`, words
with f or c, -ika). Letters: the 2021 table of en.wikipedia.org/wiki/Kazakh_alphabets. Same reading as `kk`:

| words converted from Cyrillic | before | after |
|---|---|---|
| 8,000 most frequent of seven articles of the Kazakh Wikipedia | 95.0% | 97.8% |
| 1,579 development words of the reference | 91.7% | 96.3% |

Against the reference itself, development part, 1,579 words: 72.6% before, 73.2% after (the fold of `tools/collapse_kk_latn.py`; a third kept unseen: 73.9%, 74.3%).
