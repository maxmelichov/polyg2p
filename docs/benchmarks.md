# Benchmarks

Accuracy and speed of polyg2p and six other text-to-IPA systems, on the same words and the same sentences, for the 64 built-in languages that have a word
list to compare with. [Languages, accuracy and speed](built-in-languages.md#accuracy-and-speed) has the short form of this page. The languages read by rule files are
in [languages.md](languages.md).

| System | Version | Kind | Languages here |
|---|---|---|---|
| polyg2p | this repository, 2026-12-25 | rules, lexicons and small models | 64 |
| [espeak-ng](https://github.com/espeak-ng/espeak-ng) | 1.52, through phonemizer 3.6.0 | rules and lexicons | 59 |
| [goruut](https://github.com/neurlang/goruut) | 0.8.0, through pygoruut 0.8.1 | dictionaries and small neural models | 63 |
| [gruut](https://github.com/rhasspy/gruut) | 2.4.0 | dictionaries, unknown words by a model | 13 |
| [epitran](https://github.com/dmort27/epitran) | 1.36.0 | letter rules, English through flite | 51 |
| [misaki](https://github.com/hexgrad/misaki) | 0.9.4 | dictionary, unknown words by espeak-ng | English |
| [g2p_en](https://github.com/Kyubyong/g2p) | 2.1.0 | dictionary, unknown words by a neural model | English |

## How the numbers are made

One tool, one data file. [tools/benchmark.py](../tools/benchmark.py) does every step, and every score and speed is in [benchmarks.tsv](benchmarks.tsv):

```console
uv run tools/benchmark.py words SYSTEM            # 1. every system reads the word lists
taskset -c 4 uv run tools/benchmark.py speed SYSTEM   # 2. and the sentences, on one core
uv run tools/benchmark.py score                   # 3. score everything into benchmarks.tsv and write the tables
uv run tools/benchmark.py tables --check          # 4. are the tables up to date?
```

To look at the misses of one language: `uv run tools/eval_acc.py de --data data-out --all --show 40`.

## How words are scored

The reference is Wiktionary ([WikiPron](https://github.com/CUNY-CL/wikipron)). **All words** counts every word of the list once, so rare words and names
weigh as much as common ones. **Frequent words** are up to 20,000 of the most frequent ones (1,079 in Latvian), weighted by how often they occur; it is empty where no frequency list
exists. Words are read alone. polyg2p runs with the data in the wheel, without the optional lexicons.

In each cell: percent of words read right, and in brackets the wrong sounds per 100 sounds. The best of a row is bold. A word without an answer counts as
wrong. A cell is empty when the system does not read the language as installed here.

Every system writes the same sound in its own way, so the output and the reference are folded before they are compared. There are two folds, and each
favours somebody:

- **The language's own fold** (`tools/collapse_<lang>.py`, `tools/eval_acc.py`) is fine: only real differences count, not `ɾ` for `t` or a tie bar. It was
  written while looking at polyg2p's output, so where another system uses other symbols a part of its errors is notation (Estonian and Danish most of all).
- **One coarse fold for all** ([tools/wide_fold.py](../tools/wide_fold.py)) is the same for every language and system: no stress, length, tone or diacritics, one letter
  for neighbouring vowels, one r, one l. It counts as wrong whatever only one side writes out, such as Spanish ð for d, German ʁ, the n after a Portuguese
  nasal vowel and the final glottal stop of Malay. That costs polyg2p and espeak-ng most and favours systems that copy the plain style of the reference.

Where the two folds disagree on the winner, the systems are closer than either table says. Languages in which polyg2p is first, alone or level:

<!-- first places -->

| | The language's own fold | One coarse fold for all |
|---|---|---|
| All words | 56 of 63 | 38 of 64 |
| Frequent words | 35 of 36 | 27 of 37 |

<!-- /first places -->

Other limits:

- polyg2p's rules were written with these lists at hand, so they are not a held-out test for it; the page of each language has its held-out scores. The
  dictionaries of the other systems may contain the same words.
- Chance alone moves a score by about 5 points on 300 words, 1.8 on 3,000 and 0.7 on 20,000. Uzbek, Swahili and Sinhala have fewer than 400 words, Xhosa 874.
- The words of Mandarin and Cantonese are written in traditional characters; goruut has no reading for some of them. The tones of Mandarin are written in too
  many ways for the fine fold, so only polyg2p is scored there.
- epitran's released rules for Afrikaans add ɛː to every word. epitran can read Mandarin with a dictionary that was not installed here.
- A few languages score lower than on 2026-12-22 because their readings now follow speech where Wiktionary writes a more formal form: Tamil ச as s and
  ன்ற as ndr, Hindi पहले with e, and single letters read by their names.

## All words, the language's own fold

<!-- all words, own fold -->

| Language | Code | polyg2p | espeak-ng | goruut | gruut | epitran |
|---|---|---|---|---|---|---|
| English | `en` | **70.6% (7.2)** | 61.8% (9.7) | 46.5% (18.9) | 53.9% (12.7) | 37.6% (17.0) |
| Spanish | `es` | **97.6% (0.3)** | 97.1% (0.4) | 68.5% (6.3) | 95.7% (0.6) | 64.7% (4.4) |
| Italian | `it` | **91.5% (1.1)** | 89.2% (1.3) | 59.5% (6.6) | 82.3% (2.3) | 70.3% (4.3) |
| German | `de` | **88.9% (1.9)** | 72.3% (4.5) | 42.1% (15.1) | 40.0% (13.1) | 36.6% (12.7) |
| French | `fr` | **94.5% (1.2)** | 89.9% (2.6) | 40.4% (20.3) | 90.6% (1.9) | 57.9% (9.3) |
| Portuguese | `pt` | **94.7% (0.9)** | 93.2% (1.2) | 34.9% (15.6) | 88.8% (1.9) | 29.3% (17.5) |
| Dutch | `nl` | **87.5% (2.7)** | 69.7% (6.0) | 39.5% (18.3) | 29.4% (15.2) | 23.7% (21.5) |
| Swedish | `sv` | **86.8% (3.5)** | 58.9% (12.4) | 42.0% (18.7) | 21.9% (20.2) | 26.8% (24.9) |
| Norwegian Bokmål | `nb` | **86.2% (2.5)** | 44.8% (11.9) | 43.1% (14.1) |  |  |
| Danish | `da` | 86.9% (3.0) | 11.6% (35.9) | **87.4% (4.7)** |  |  |
| Afrikaans | `af` | **87.3% (3.3)** | 84.2% (4.7) | 26.0% (26.1) |  | 0.4% (40.4) |
| Luxembourgish | `lb` | **94.8% (1.1)** | 71.5% (6.4) | 26.5% (23.0) | 91.6% (1.9) |  |
| Catalan | `ca` | **95.8% (0.6)** | 92.5% (1.2) | 4.8% (35.0) |  | 7.6% (28.6) |
| Romanian | `ro` | 98.8% (0.2) | 97.3% (0.5) | 81.0% (3.7) |  | **98.9% (0.2)** |
| Latin | `la` | **97.9% (0.3)** | 95.6% (0.6) | 73.5% (3.6) |  |  |
| Greek | `el` | **98.6% (0.3)** | 93.1% (1.0) | 46.2% (10.4) |  |  |
| Albanian | `sq` | 90.9% (2.1) | 75.8% (4.7) | 79.1% (4.8) |  | **91.1% (2.0)** |
| Russian | `ru` | **94.6% (0.7)** | 31.2% (11.0) | 6.4% (23.3) | 8.2% (20.5) | 7.3% (21.9) |
| Ukrainian | `uk` | **98.9% (0.2)** | 61.3% (6.0) | 79.0% (3.6) |  | 21.1% (17.3) |
| Belarusian | `be` | **94.6% (0.8)** | 91.7% (1.3) | 87.3% (2.2) |  |  |
| Polish | `pl` | **99.0% (0.2)** | 97.5% (0.4) | 95.3% (0.9) |  | 97.5% (0.5) |
| Czech | `cs` | **97.9% (0.4)** | 94.2% (0.9) | 78.3% (3.6) | 96.5% (0.8) | 67.1% (6.5) |
| Slovak | `sk` | **92.2% (1.3)** | 72.6% (6.9) | 71.8% (4.7) |  |  |
| Slovenian | `sl` | **98.1% (0.3)** | 88.9% (2.6) | 23.5% (22.4) |  | 91.6% (1.4) |
| Croatian | `hr` | **98.7% (0.2)** | 96.9% (0.6) | 95.7% (0.7) |  | 98.6% (0.2) |
| Serbian | `sr` | **98.9% (0.1)** | 97.0% (0.6) | 97.9% (0.3) |  | 75.7% (3.2) |
| Macedonian | `mk` | **99.7% (0.0)** | 94.6% (0.8) | 96.7% (0.5) |  |  |
| Bulgarian | `bg` | **90.5% (1.4)** | 52.9% (7.9) | 64.1% (5.3) |  |  |
| Lithuanian | `lt` | **92.9% (0.8)** | 24.7% (16.6) | 66.9% (4.9) |  | 41.8% (8.8) |
| Latvian | `lv` | **92.7% (1.4)** | 73.9% (4.9) | 81.7% (4.1) |  | 89.3% (2.5) |
| Estonian | `et` | **99.0% (0.3)** | 24.2% (19.7) | 92.4% (1.7) |  | 56.2% (9.5) |
| Finnish | `fi` | **99.2% (0.1)** | **99.2% (0.1)** | 65.8% (3.7) |  | 37.7% (8.2) |
| Hungarian | `hu` | **98.8% (0.2)** | 91.3% (1.2) | 82.6% (3.5) |  | 88.1% (1.8) |
| Turkish | `tr` | **98.8% (0.3)** | 98.7% (0.3) | 67.6% (7.8) |  | 96.5% (0.7) |
| Azerbaijani | `az` | **93.7% (1.2)** | 88.7% (2.1) | 89.8% (1.9) |  | 80.0% (3.4) |
| Kazakh | `kk` | **88.0% (2.3)** | 57.5% (12.1) | 80.3% (4.6) |  | 41.9% (18.6) |
| Uzbek | `uz` | **95.2% (1.4)** | 39.1% (16.5) | 43.9% (14.7) |  | **95.2% (1.2)** |
| Mongolian | `mn` | **91.6% (2.1)** |  | 65.1% (10.1) |  | 85.8% (4.0) |
| Georgian | `ka` | **99.9% (0.0)** | 86.9% (1.7) | 96.7% (0.4) |  | 4.8% (29.6) |
| Armenian | `hy` | **95.6% (0.7)** | 82.1% (2.9) | 9.3% (14.1) |  |  |
| Arabic (MSA) | `ar` | **78.4% (4.9)** | 42.4% (14.9) | 10.4% (28.9) | 45.9% (14.8) | 4.8% (29.3) |
| Hindi | `hi` | **94.2% (1.1)** | 73.6% (5.2) | 27.7% (24.2) |  | 58.1% (8.3) |
| Marathi | `mr` | **95.5% (0.9)** | 69.1% (7.1) | 30.2% (26.6) |  | 59.3% (9.0) |
| Nepali | `ne` | 85.3% (3.8) | 44.7% (20.3) | **87.8% (5.6)** |  | 73.3% (6.5) |
| Bengali | `bn` | **76.8% (4.8)** | 50.8% (12.1) | 53.4% (22.7) |  | 30.0% (22.9) |
| Punjabi | `pa` | **89.5% (3.0)** | 32.8% (26.6) | 26.8% (38.6) |  | 69.0% (8.9) |
| Gujarati | `gu` | **91.9% (1.6)** | 65.8% (7.6) | 51.4% (24.8) |  |  |
| Tamil | `ta` | **80.3% (4.9)** | 45.5% (11.7) | 29.5% (22.3) |  | 43.7% (10.3) |
| Telugu | `te` | **99.3% (0.1)** | 79.9% (3.6) | 31.1% (24.8) |  | 59.5% (6.5) |
| Kannada | `kn` | **99.4% (0.2)** | 62.8% (6.9) | 85.5% (7.0) |  | 83.9% (2.6) |
| Malayalam | `ml` | **87.4% (1.9)** | 60.1% (6.9) | 12.9% (33.6) |  | 48.1% (9.0) |
| Sinhala | `si` | 93.7% (1.5) | 88.1% (2.3) | 78.0% (10.8) |  | **95.2% (1.2)** |
| Cantonese | `yue` | **92.4% (1.2)** | 78.8% (6.1) | 54.7% (11.4) |  |  |
| Korean | `ko` | **96.0% (0.6)** | 59.1% (10.0) | 67.3% (16.8) |  | 80.9% (3.0) |
| Vietnamese | `vi` | **96.6% (2.2)** | 72.7% (11.5) | 21.1% (33.5) |  | 0.0% (38.2) |
| Indonesian | `id` | **91.6% (1.5)** | 78.8% (3.5) | 65.4% (7.8) |  | 68.3% (6.4) |
| Malay | `ms` | **92.4% (1.6)** | 78.7% (4.3) | 54.9% (12.0) |  | 61.5% (8.1) |
| Tagalog | `tl` | **94.3% (1.2)** |  | 62.1% (7.3) |  | 83.6% (3.2) |
| Swahili | `sw` | 97.4% (0.6) | 96.1% (1.4) | 73.9% (6.0) | 92.5% (1.6) | **98.0% (0.4)** |
| Hausa | `ha` | **99.1% (0.2)** |  | 50.1% (13.0) |  | 80.0% (3.8) |
| Zulu | `zu` | 99.3% (0.1) |  | **99.4% (0.2)** |  | 91.0% (1.4) |
| Xhosa | `xh` | **98.7% (0.2)** |  |  |  | 83.6% (3.4) |
| Esperanto | `eo` | **99.8% (0.0)** | **99.8% (0.0)** | 97.1% (0.4) |  | 99.7% (0.1) |

<!-- /all words, own fold -->

## Frequent words, the language's own fold

<!-- frequent words, own fold -->

| Language | Code | polyg2p | espeak-ng | goruut | gruut | epitran |
|---|---|---|---|---|---|---|
| English | `en` | **98.0% (0.6)** | 96.7% (1.0) | 68.2% (13.2) | 97.4% (0.8) | 76.2% (7.3) |
| Spanish | `es` | **99.6% (0.1)** | 99.3% (0.2) | 64.9% (14.0) | 99.2% (0.3) | 88.7% (3.0) |
| Italian | `it` | **99.0% (0.3)** | 87.1% (3.0) | 71.5% (8.1) | 94.3% (1.6) | 86.4% (3.6) |
| German | `de` | **98.2% (0.7)** | 96.6% (1.3) | 61.7% (19.4) | 87.9% (4.4) | 75.3% (8.4) |
| French | `fr` | **99.1% (0.3)** | 97.7% (1.0) | 65.5% (18.0) | 98.0% (1.6) | 69.5% (13.3) |
| Portuguese | `pt` | **99.6% (0.1)** | 96.9% (2.9) | 52.1% (17.9) | 93.0% (2.0) | 49.4% (19.3) |
| Dutch | `nl` | **99.3% (0.4)** | 96.9% (1.4) | 53.1% (21.1) | 69.7% (10.9) | 60.3% (21.9) |
| Swedish | `sv` | **98.9% (0.6)** | 95.7% (2.4) | 61.2% (17.3) | 72.9% (11.4) | 63.2% (18.8) |
| Norwegian Bokmål | `nb` | **93.4% (2.7)** | 69.4% (16.2) | 65.9% (21.7) |  |  |
| Danish | `da` | **89.5% (4.2)** | 47.9% (27.4) | 81.6% (9.8) |  |  |
| Catalan | `ca` | **94.1% (1.6)** | 93.2% (1.8) | 28.1% (35.1) |  | 29.8% (27.3) |
| Romanian | `ro` | **98.1% (0.6)** | 97.8% (0.7) | 78.9% (9.4) |  | 97.5% (0.7) |
| Greek | `el` | **99.3% (0.2)** | 81.0% (13.4) | 57.7% (16.5) |  |  |
| Russian | `ru` | **99.0% (0.3)** | 62.4% (9.3) | 32.3% (23.5) | 50.0% (16.1) | 47.8% (17.6) |
| Ukrainian | `uk` | **99.3% (0.2)** | 79.5% (5.4) | 61.3% (12.1) |  | 44.3% (18.5) |
| Polish | `pl` | **99.8% (0.1)** | 91.5% (2.1) | 79.3% (11.0) |  | 91.6% (2.1) |
| Czech | `cs` | **99.9% (0.1)** | 96.4% (1.0) | 83.8% (4.3) | 94.8% (3.0) | 81.5% (6.3) |
| Slovak | `sk` | **94.2% (1.7)** | 70.4% (14.9) | 85.1% (4.7) |  |  |
| Slovenian | `sl` | **97.2% (1.1)** | 85.7% (7.8) | 68.3% (20.0) |  | 95.6% (1.7) |
| Croatian | `hr` | **98.9% (0.3)** | 98.7% (0.4) | 85.6% (6.7) |  | **98.9% (0.3)** |
| Macedonian | `mk` | **99.7% (0.1)** | 91.7% (2.6) | 86.1% (4.6) |  |  |
| Bulgarian | `bg` | **83.4% (4.7)** | 76.9% (7.9) | 73.0% (9.7) |  |  |
| Lithuanian | `lt` | **97.7% (0.6)** | 78.3% (7.1) | 65.2% (10.2) |  | 89.8% (2.7) |
| Latvian | `lv` | 93.6% (2.0) | 81.9% (5.8) | 77.7% (7.6) |  | **93.9% (2.5)** |
| Finnish | `fi` | **99.5% (0.2)** | **99.5% (0.2)** | 65.5% (7.8) |  | 63.5% (8.9) |
| Hungarian | `hu` | **99.8% (0.1)** | 95.2% (1.0) | 66.5% (10.3) |  | 92.1% (2.0) |
| Turkish | `tr` | **99.7% (0.1)** | **99.7% (0.1)** | 60.9% (13.8) |  | 99.6% (0.1) |
| Arabic (MSA) | `ar` | **95.5% (1.5)** | 73.3% (8.1) | 33.4% (29.5) | 66.3% (12.2) | 19.3% (30.3) |
| Hindi | `hi` | **98.3% (0.6)** | 93.3% (2.1) | 47.5% (21.7) |  | 74.1% (7.9) |
| Bengali | `bn` | **88.7% (2.6)** | 73.0% (8.0) | 67.5% (16.9) |  | 50.2% (19.4) |
| Tamil | `ta` | **84.9% (4.5)** | 54.3% (11.2) | 32.1% (22.3) |  | 53.6% (10.0) |
| Korean | `ko` | **99.3% (0.2)** | 88.2% (5.8) | 61.2% (19.3) |  | 93.8% (2.0) |
| Vietnamese | `vi` | **99.9% (0.0)** | 74.5% (5.2) | 17.6% (35.9) |  | 0.0% (37.0) |
| Indonesian | `id` | **99.6% (0.1)** | 88.4% (2.4) | 72.1% (7.9) |  | 87.4% (2.7) |
| Malay | `ms` | **98.7% (0.3)** | 95.5% (1.1) | 68.6% (9.7) |  | 75.3% (5.8) |
| Tagalog | `tl` | **99.2% (0.3)** |  | 81.9% (7.2) |  | 89.5% (4.8) |

<!-- /frequent words, own fold -->

## All words, one coarse fold

<!-- all words, coarse fold -->

| Language | Code | polyg2p | espeak-ng | goruut | gruut | epitran |
|---|---|---|---|---|---|---|
| English | `en` | **55.8% (10.6)** | 50.0% (12.6) | 39.9% (20.6) | 49.3% (14.6) | 44.7% (13.8) |
| Spanish | `es` | 54.4% (6.2) | 54.1% (6.3) | 42.8% (9.6) | 80.4% (2.6) | **84.2% (1.9)** |
| Italian | `it` | 97.8% (0.3) | **97.9% (0.3)** | 75.3% (3.5) | 96.2% (0.5) | 87.1% (2.3) |
| German | `de` | 36.5% (11.4) | 32.6% (13.2) | 22.4% (20.0) | **40.9% (13.4)** | 23.3% (17.9) |
| French | `fr` | **94.6% (1.1)** | 91.2% (2.2) | 43.4% (16.7) | 87.4% (2.3) | 28.8% (18.4) |
| Portuguese | `pt` | 51.8% (10.0) | 51.5% (10.1) | 23.6% (21.4) | **94.2% (1.1)** | 36.2% (12.9) |
| Dutch | `nl` | **81.7% (2.9)** | 63.9% (6.2) | 49.2% (10.4) | 73.6% (4.8) | 33.1% (13.0) |
| Swedish | `sv` | 64.8% (8.6) | 54.3% (11.5) | 45.7% (14.6) | **76.2% (5.7)** | 65.6% (9.0) |
| Norwegian Bokmål | `nb` | **66.6% (6.5)** | 36.2% (16.6) | 34.4% (18.0) |  |  |
| Danish | `da` | 80.8% (4.3) | 42.1% (15.9) | **89.1% (4.1)** |  |  |
| Afrikaans | `af` | **79.4% (4.5)** | 69.6% (6.7) | 26.4% (24.3) |  | 0.4% (40.7) |
| Luxembourgish | `lb` | **56.4% (13.2)** | 45.6% (17.0) | 13.8% (32.5) | 55.0% (14.0) |  |
| Catalan | `ca` | **94.5% (0.8)** | 92.3% (1.2) | 7.0% (32.3) |  | 8.7% (29.7) |
| Romanian | `ro` | **96.6% (0.6)** | 96.1% (0.7) | 81.2% (3.5) |  | 92.4% (1.2) |
| Latin | `la` | 70.8% (3.9) | 69.8% (4.1) | **74.3% (3.4)** |  |  |
| Greek | `el` | **90.2% (1.4)** | 80.2% (2.7) | 47.7% (9.7) |  |  |
| Albanian | `sq` | 89.7% (1.9) | 84.4% (2.9) | 86.3% (3.0) |  | **92.0% (1.5)** |
| Russian | `ru` | **95.9% (0.6)** | 20.0% (15.1) | 15.9% (17.4) | 11.7% (21.5) | 13.6% (19.7) |
| Ukrainian | `uk` | 53.7% (7.1) | 42.4% (10.6) | **83.8% (2.5)** |  | 52.4% (7.3) |
| Belarusian | `be` | **99.8% (0.0)** | 99.2% (0.2) | 90.3% (1.8) |  |  |
| Polish | `pl` | 82.9% (2.3) | 82.0% (2.5) | **95.7% (0.7)** |  | 89.0% (1.5) |
| Czech | `cs` | **98.6% (0.3)** | 96.5% (0.6) | 87.2% (2.2) | 97.8% (0.6) | 69.9% (6.0) |
| Slovak | `sk` | **95.9% (0.8)** | 79.2% (3.8) | 81.7% (3.2) |  |  |
| Slovenian | `sl` | **94.8% (0.9)** | 85.6% (3.1) | 92.1% (1.4) |  | 83.8% (2.8) |
| Croatian | `hr` | **99.6% (0.1)** | 95.7% (0.8) | 97.6% (0.4) |  | 99.5% (0.1) |
| Serbian | `sr` | **99.7% (0.0)** | 96.0% (0.8) | 98.8% (0.2) |  | **99.7% (0.0)** |
| Macedonian | `mk` | **99.6% (0.1)** | 92.1% (1.0) | 97.2% (0.4) |  |  |
| Bulgarian | `bg` | **85.2% (1.8)** | 81.0% (2.4) | 73.3% (3.6) |  |  |
| Lithuanian | `lt` | 74.3% (2.8) | 42.7% (9.1) | **87.8% (1.5)** |  | 67.3% (4.1) |
| Latvian | `lv` | **87.8% (2.6)** | 81.2% (3.9) | 79.2% (4.7) |  | 67.3% (7.0) |
| Estonian | `et` | **99.0% (0.3)** | 83.2% (2.9) | 96.1% (1.1) |  | 62.5% (6.8) |
| Finnish | `fi` | 98.1% (0.2) | **98.2% (0.2)** | 97.2% (0.4) |  | 93.8% (0.7) |
| Hungarian | `hu` | 56.5% (8.3) | 52.6% (9.3) | 87.6% (2.2) |  | **87.7% (1.8)** |
| Turkish | `tr` | **75.8% (4.5)** | 70.7% (5.9) | 51.9% (11.5) |  | 73.3% (5.0) |
| Azerbaijani | `az` | 82.7% (3.1) | 82.1% (3.4) | **85.9% (3.0)** |  | 70.0% (5.5) |
| Kazakh | `kk` | 62.8% (7.2) | 32.7% (19.3) | **74.2% (5.7)** |  | 35.3% (17.5) |
| Uzbek | `uz` | **97.0% (1.1)** | 27.9% (24.2) | 50.3% (12.9) |  | **97.0% (0.8)** |
| Mongolian | `mn` | 39.6% (15.4) |  | 21.0% (25.3) |  | **43.9% (14.0)** |
| Georgian | `ka` | 84.8% (2.1) | 75.2% (3.6) | **97.3% (0.4)** |  | 75.7% (3.4) |
| Armenian | `hy` | 88.3% (1.8) | 76.6% (3.7) | **92.9% (1.1)** |  |  |
| Arabic (MSA) | `ar` | **81.7% (4.6)** | 59.6% (11.9) | 19.9% (25.3) | 58.6% (11.7) | 13.0% (25.8) |
| Hindi | `hi` | **74.3% (4.7)** | 63.0% (7.4) | 35.0% (21.2) |  | 67.0% (7.0) |
| Marathi | `mr` | 55.6% (8.8) | 52.2% (11.1) | 35.3% (22.5) |  | **67.3% (7.8)** |
| Nepali | `ne` | 65.9% (9.4) | 35.9% (22.5) | **88.3% (5.2)** |  | 73.7% (6.9) |
| Bengali | `bn` | **87.1% (2.7)** | 67.7% (7.4) | 56.6% (19.1) |  | 51.2% (11.7) |
| Punjabi | `pa` | **80.4% (5.2)** | 41.7% (18.7) | 26.6% (37.8) |  | 63.6% (10.3) |
| Gujarati | `gu` | **61.0% (8.1)** | 48.5% (12.4) | 54.4% (22.7) |  |  |
| Tamil | `ta` | **80.2% (3.2)** | 76.7% (4.0) | 25.6% (22.7) |  | 56.2% (8.0) |
| Telugu | `te` | **98.5% (0.3)** | 91.1% (2.2) | 37.5% (22.9) |  | 29.6% (18.1) |
| Kannada | `kn` | **98.4% (0.5)** | 98.3% (0.7) | 86.8% (6.1) |  | 84.0% (3.1) |
| Malayalam | `ml` | **88.6% (1.8)** | 38.7% (13.6) | 14.6% (34.2) |  | 61.6% (7.5) |
| Sinhala | `si` | 45.5% (14.8) | 40.5% (15.4) | **67.2% (15.5)** |  | 61.1% (12.9) |
| Mandarin | `zh` | **81.9% (3.5)** | 20.2% (32.2) | 13.7% (63.5) |  |  |
| Cantonese | `yue` | **97.3% (0.6)** | 13.8% (37.6) | 71.9% (9.5) |  |  |
| Korean | `ko` | 55.3% (8.9) | 29.9% (16.3) | **62.6% (18.9)** |  | 30.3% (16.7) |
| Vietnamese | `vi` | 53.9% (22.4) | 52.1% (24.4) | **75.7% (12.9)** |  | 73.9% (14.7) |
| Indonesian | `id` | **90.8% (1.5)** | 77.8% (3.7) | 66.8% (7.0) |  | 77.5% (4.6) |
| Malay | `ms` | **86.0% (2.7)** | 69.7% (6.2) | 55.5% (11.0) |  | 61.1% (8.4) |
| Tagalog | `tl` | **96.6% (0.6)** |  | 80.7% (3.9) |  | 91.3% (1.8) |
| Swahili | `sw` | 52.8% (11.6) | 52.1% (12.4) | 71.0% (8.3) | **76.5% (5.9)** | 73.0% (6.0) |
| Hausa | `ha` | **98.9% (0.2)** |  | 48.1% (13.1) |  | 95.9% (1.0) |
| Zulu | `zu` | 89.1% (2.2) |  | **99.3% (0.2)** |  | 71.8% (5.0) |
| Xhosa | `xh` | 53.5% (9.8) |  |  |  | **60.1% (9.3)** |
| Esperanto | `eo` | **99.8% (0.0)** | **99.8% (0.0)** | 98.2% (0.3) |  | **99.8% (0.0)** |

<!-- /all words, coarse fold -->

## Frequent words, one coarse fold

<!-- frequent words, coarse fold -->

| Language | Code | polyg2p | espeak-ng | goruut | gruut | epitran |
|---|---|---|---|---|---|---|
| English | `en` | 88.7% (3.7) | 88.6% (3.8) | 67.7% (13.8) | **93.7% (2.2)** | 86.9% (4.1) |
| Spanish | `es` | 85.7% (3.8) | 85.7% (3.8) | 58.8% (15.6) | 88.8% (3.1) | **95.2% (1.2)** |
| Italian | `it` | 99.7% (0.1) | **99.8% (0.1)** | 85.8% (3.6) | 98.2% (0.5) | 96.7% (1.1) |
| German | `de` | **80.6% (6.6)** | 80.2% (7.0) | 51.3% (20.7) | 79.9% (7.3) | 70.2% (12.3) |
| French | `fr` | **99.7% (0.1)** | 98.5% (0.6) | 67.3% (16.2) | 98.2% (1.5) | 56.7% (19.8) |
| Portuguese | `pt` | 62.0% (12.8) | 59.8% (15.4) | 46.6% (19.6) | **97.3% (0.9)** | 66.2% (11.4) |
| Dutch | `nl` | **97.4% (0.8)** | 94.4% (1.9) | 58.8% (14.4) | 95.4% (1.9) | 67.3% (11.6) |
| Swedish | `sv` | 89.4% (4.7) | 91.3% (4.1) | 66.4% (14.1) | **94.3% (3.0)** | 83.4% (8.1) |
| Norwegian Bokmål | `nb` | **89.9% (4.6)** | 68.2% (14.3) | 75.8% (17.0) |  |  |
| Danish | `da` | **87.3% (5.4)** | 72.8% (12.2) | 86.7% (5.8) |  |  |
| Catalan | `ca` | **93.7% (1.7)** | 93.2% (1.8) | 32.6% (31.5) |  | 47.2% (22.2) |
| Romanian | `ro` | **97.5% (0.8)** | **97.5% (0.8)** | 81.3% (8.6) |  | 94.7% (1.6) |
| Greek | `el` | **97.1% (0.9)** | 77.3% (14.6) | 60.3% (14.7) |  |  |
| Russian | `ru` | **99.3% (0.3)** | 58.2% (11.6) | 49.1% (15.2) | 52.8% (16.5) | 55.3% (14.9) |
| Ukrainian | `uk` | **82.2% (4.5)** | 77.0% (6.5) | 70.7% (7.9) |  | 82.1% (4.6) |
| Polish | `pl` | **91.3% (2.2)** | 83.4% (4.3) | 81.6% (8.4) |  | 88.0% (3.1) |
| Czech | `cs` | **99.9% (0.1)** | 96.9% (0.8) | 89.2% (3.0) | 95.6% (3.0) | 82.3% (5.9) |
| Slovak | `sk` | **94.9% (1.6)** | 74.0% (9.0) | 88.1% (4.0) |  |  |
| Slovenian | `sl` | **97.6% (0.9)** | 85.2% (5.3) | 93.5% (2.3) |  | 94.4% (2.0) |
| Croatian | `hr` | **100.0% (0.0)** | 97.7% (0.7) | 94.0% (1.9) |  | **100.0% (0.0)** |
| Macedonian | `mk` | **99.7% (0.1)** | 89.7% (3.0) | 87.1% (4.2) |  |  |
| Bulgarian | `bg` | 91.9% (2.4) | **95.7% (1.3)** | 91.2% (2.7) |  |  |
| Lithuanian | `lt` | **93.8% (1.8)** | 86.4% (3.8) | 78.6% (5.7) |  | 92.6% (2.3) |
| Latvian | `lv` | **96.5% (1.2)** | 93.3% (2.5) | 81.8% (6.2) |  | 89.4% (3.7) |
| Finnish | `fi` | **99.6% (0.2)** | **99.6% (0.1)** | 86.2% (3.1) |  | 98.1% (0.5) |
| Hungarian | `hu` | 67.3% (8.8) | 65.8% (9.3) | 77.6% (5.9) |  | **94.6% (1.4)** |
| Turkish | `tr` | **82.1% (4.9)** | 78.5% (6.6) | 50.2% (17.4) |  | 81.3% (5.2) |
| Arabic (MSA) | `ar` | **96.1% (1.3)** | 83.1% (6.3) | 52.2% (20.5) | 79.0% (7.4) | 28.6% (24.9) |
| Hindi | `hi` | 76.6% (6.9) | 75.9% (7.6) | 54.2% (17.5) |  | **78.6% (7.0)** |
| Bengali | `bn` | **93.3% (1.7)** | 80.0% (5.5) | 71.9% (13.6) |  | 63.5% (11.6) |
| Tamil | `ta` | 85.0% (3.2) | **87.5% (2.7)** | 37.4% (20.0) |  | 62.9% (8.4) |
| Mandarin | `zh` | **74.7% (7.5)** | 38.7% (30.0) | 43.4% (31.5) |  |  |
| Korean | `ko` | **83.8% (6.0)** | 56.4% (16.6) | 62.6% (17.5) |  | 74.3% (9.6) |
| Vietnamese | `vi` | 53.3% (24.0) | 53.3% (24.0) | **78.3% (10.6)** |  | 74.4% (14.0) |
| Indonesian | `id` | **97.6% (0.5)** | 85.0% (3.2) | 71.1% (7.7) |  | 91.6% (1.8) |
| Malay | `ms` | **88.2% (2.6)** | 82.6% (3.9) | 71.4% (8.9) |  | 75.2% (6.0) |
| Tagalog | `tl` | **99.5% (0.2)** |  | 90.7% (3.3) |  | 92.8% (4.0) |

<!-- /frequent words, coarse fold -->

## English, all seven systems

<!-- english -->

| System | All words | Frequent words | All words, coarse fold | Frequent words, coarse fold | Sentences per second |
|---|---|---|---|---|---|
| polyg2p | **70.6% (7.2)** | **98.0% (0.6)** | **55.8% (10.6)** | 88.7% (3.7) | 108,690 |
| espeak-ng | 61.8% (9.7) | 96.7% (1.0) | 50.0% (12.6) | 88.6% (3.8) | 20,326 |
| goruut | 46.5% (18.9) | 68.2% (13.2) | 39.9% (20.6) | 67.7% (13.8) | 970 |
| gruut | 53.9% (12.7) | 97.4% (0.8) | 49.3% (14.6) | **93.7% (2.2)** | 1,292 |
| epitran | 37.6% (17.0) | 76.2% (7.3) | 44.7% (13.8) | 86.9% (4.1) | 204 |
| misaki | 65.0% (8.7) | 95.7% (1.3) | 52.2% (12.9) | 86.7% (6.0) | 956 |
| g2p_en | 53.8% (16.5) | 95.8% (1.4) | 49.8% (17.9) | 92.8% (2.5) | 5,689 |

<!-- /english -->

The unknown-word model does the work for most of the English list: it is mostly rare words, names and acronyms. CMUdict and
Wiktionary disagree mostly on how reduced vowels are written; with unstressed ɪ = ə (`--lenient`) the frequent words score higher
for both systems.

Russian stress is scored through vowel reduction. It uses the `ru_*.lex` dictionaries and the context model; see
[russian.md](russian.md).

The optional lexicons come from Wiktionary too, so scoring them on Wiktionary is optimistic. Built from 90% of WikiPron and
scored on the other 10% (2026-11-03, before the Swedish NST lexicon):

| | rules only | with lexicon |
|---|---|---|
| Dutch | 82.1% | 83.9% |
| Swedish | 68.7% | 71.7% |
| Portuguese | 94.2% | 94.2% |

The Portuguese lexicon stores only the open or closed e and o of words the rules misjudge.

## Speed

Sentences per second on one core of an AMD Ryzen 9 7950X, without start-up: the fastest of the last three runs, as other programs use the machine, over up to
20,000 Tatoeba sentences (the same for every system; Sinhala, Gujarati and Zulu have fewer than 200 and are left out). A system that needs more than
5 seconds is timed on the sentences it has read by then.

- polyg2p is timed inside Rust (`examples/speed.rs`). espeak-ng is called through phonemizer in its batch mode, so the Python wrapper is a part of its time.
  goruut is called through its Python package, which sends each sentence to a local server, and that is a part of its time too. The others are Python.
- gruut's dictionaries come without a database index, and as installed it reads 2 to 82 sentences per second. The table gives its speed after
  `CREATE INDEX w ON word_phonemes(word)` in each of them.
- Russian and Arabic are slow in polyg2p because a neural model reads the whole sentence.

<!-- speed -->

| Language | Code | polyg2p | espeak-ng | goruut | gruut | epitran |
|---|---|---|---|---|---|---|
| English | `en` | **108,690** | 20,326 | 970 | 1,292 | 204 |
| Spanish | `es` | **137,310** | 40,028 | 1,066 | 1,732 | 12,970 |
| Italian | `it` | **56,760** | 33,078 | 931 | 994 | 14,615 |
| German | `de` | **27,720** | 24,598 | 1,148 | 1,601 | 6,602 |
| French | `fr` | **93,010** | 23,469 | 1,178 | 1,321 | 5,581 |
| Portuguese | `pt` | **81,370** | 24,031 | 942 | 1,892 | 10,383 |
| Dutch | `nl` | **90,620** | 37,710 | 961 | 423 | 14,798 |
| Swedish | `sv` | 160,560 † | 46,164 | 1,100 | 1,400 | 16,597 |
| Norwegian Bokmål | `nb` | **62,630** | 48,152 | 1,254 |  |  |
| Danish | `da` | 59,420 † | 9,751 | 907 |  |  |
| Afrikaans | `af` | **92,520** | 24,969 | 1,424 |  | 17,466 |
| Luxembourgish | `lb` | 49,020 | **68,028** | 929 | 1,876 |  |
| Catalan | `ca` | **122,910** | 25,698 | 740 |  | 10,100 |
| Romanian | `ro` | **113,590** | 35,529 | 1,032 |  | 12,329 |
| Latin | `la` | **167,250** | 42,769 | 600 |  |  |
| Greek | `el` | **51,700** | 22,942 | 1,078 |  |  |
| Albanian | `sq` | **149,340** | 51,329 | 727 |  | 18,588 |
| Russian | `ru` | 4,230 | **31,795** | 1,391 | 1,982 | 9,381 |
| Ukrainian | `uk` | **116,080** | 53,542 | 1,071 |  | 17,887 |
| Belarusian | `be` | **63,480** | 44,114 | 762 |  |  |
| Polish | `pl` | **130,060** | 38,720 | 851 |  | 12,081 |
| Czech | `cs` | **86,330** | 52,816 | 536 | 585 | 16,586 |
| Slovak | `sk` | **90,570** | 48,472 | 633 |  |  |
| Slovenian | `sl` | 41,030 | **53,457** | 816 |  | 19,157 |
| Croatian | `hr` | **117,420** | 45,274 | 808 |  | 21,985 |
| Serbian | `sr` | **96,670** | 44,178 | 869 |  | 18,351 |
| Macedonian | `mk` | **154,800** | 45,376 | 1,436 |  |  |
| Bulgarian | `bg` | **114,620** | 44,527 | 1,604 |  |  |
| Lithuanian | `lt` | 19,120 | **51,527** | 598 |  | 10,968 |
| Latvian | `lv` | **80,870** | 37,396 | 653 |  | 13,392 |
| Estonian | `et` | **171,360** | 54,347 | 724 |  | 19,356 |
| Finnish | `fi` | **69,830** | 49,904 | 578 |  | 13,961 |
| Hungarian | `hu` | **118,840** | 17,258 | 978 |  | 14,062 |
| Turkish | `tr` | **74,340** | 44,264 | 948 |  | 18,673 |
| Azerbaijani | `az` | **89,560** | 56,119 | 630 |  | 18,568 |
| Kazakh | `kk` | 34,500 | **38,203** | 365 |  | 8,502 |
| Uzbek | `uz` | **97,340** | 52,103 | 570 |  | 25,084 |
| Mongolian | `mn` | **30,820** |  | 734 |  | 17,687 |
| Georgian | `ka` | **165,290** | 62,450 | 761 |  | 24,014 |
| Armenian | `hy` | **60,950** | 56,364 | 864 |  |  |
| Arabic (MSA) | `ar` | 480 | **46,610** | 950 | 113 | 25,440 |
| Hindi | `hi` | **144,460** | 45,397 | 1,215 |  | 12,864 |
| Marathi | `mr` | **182,830** | 45,803 | 1,148 |  | 13,033 |
| Nepali | `ne` | **89,520** | 14,908 | 801 |  | 14,773 |
| Bengali | `bn` | **63,860** | 38,142 | 613 |  | 8,113 |
| Punjabi | `pa` | 34,780 | **35,361** | 1,110 |  | 10,897 |
| Tamil | `ta` | **64,160** | 7,874 | 868 |  | 13,807 |
| Telugu | `te` | **122,460** | 51,231 | 715 |  | 14,869 |
| Kannada | `kn` | **55,290** | 50,658 | 580 |  | 14,053 |
| Malayalam | `ml` | **70,530** | 40,585 | 975 |  | 11,010 |
| Mandarin | `zh` | **116,950** | 20,972 | 139 |  |  |
| Cantonese | `yue` | **15,520** | 8,411 | 74 |  |  |
| Korean | `ko` | **95,250** | 52,962 | 684 |  | 8,121 |
| Vietnamese | `vi` | **46,910** | 26,729 | 1,169 |  | 7,877 |
| Indonesian | `id` | **166,060** | 49,529 | 1,277 |  | 18,301 |
| Malay | `ms` | **63,410** | 34,131 | 1,557 |  | 13,246 |
| Tagalog | `tl` | **119,930** |  | 755 |  | 6,287 |
| Swahili | `sw` | **147,890** | 41,562 | 1,110 | 1,519 | 11,377 |
| Hausa | `ha` | **161,280** |  | 581 |  | 12,769 |
| Xhosa | `xh` | **112,970** |  |  |  | 21,079 |
| Esperanto | `eo` | **187,820** | 39,986 | 1,092 |  | 13,014 |

† Timed before the model of 2027-01-01. Now about 59,000 (Swedish) and 52,000 (Danish) sentences of Tatoeba per second, [timed on a laptop](results/da.md#a-model-for-the-words-the-lexicon-does-not-have-2027-01-01).

<!-- /speed -->

### An Apple M5 laptop, one core and ten

Sentences per second on up to 20,000 Tatoeba sentences per language, Apple M5 laptop with 10 cores, 2026-12-22. One core: `examples/speed.rs`,
first pass over the text, without start-up. All cores: the CLI, start-up included. espeak-ng 1.52 runs in one process through `phonemizer` in
batch mode.

| Language | polyg2p, one core | espeak-ng, one core | one core against one | polyg2p, all 10 cores |
|---|---|---|---|---|
| French | 168k/s | 30k/s | **5.6×** | 322k/s |
| Spanish | 260k/s | 62k/s | **4.2×** | 469k/s |
| Italian | 182k/s | 45k/s | **4.0×** | 481k/s |
| Portuguese | 135k/s | 34k/s | **4.0×** | 328k/s |
| English | 122k/s | 31k/s | **3.9×** | 317k/s |
| Indonesian | 289k/s | 79k/s | **3.7×** | 351k/s |
| Polish | 166k/s | 57k/s | **2.9×** | 330k/s |
| Vietnamese | 91k/s | 34k/s | **2.7×** | 188k/s |
| Greek | 83k/s | 37k/s | **2.2×** | 236k/s |
| Turkish | 122k/s | 63k/s | **1.9×** | 290k/s |
| Hindi | 126k/s | 68k/s | **1.9×** | 301k/s |
| Czech | 139k/s | 81k/s | **1.7×** | 240k/s |
| Korean | 112k/s | 85k/s | **1.3×** | 249k/s |
| Finnish | 90k/s | 77k/s | **1.2×** | 176k/s |
| Bengali | 48k/s | 59k/s | 0.8× | 115k/s |
| Belarusian | 52k/s | 65k/s | 0.8× | 118k/s |
| Persian | 1k/s | 9k/s | 1/9 | 5k/s |
| Russian | 1k/s | 44k/s | 1/44 | 3k/s |

Russian, Persian, Urdu and Arabic run a neural model over the sentence and are much slower than espeak-ng: about 400 to 1,300 sentences
per second on one core. That is roughly 1 to 2.5 ms per sentence, far below the cost of speech synthesis. Bengali and Belarusian read every
new word with a small model.

Earlier versions of this page gave espeak-ng about 10k sentences per second and polyg2p 35 to 65 times that. Those numbers compared all
cores with one, and espeak-ng measured faster when it was run again; they are replaced by the table above.

An unknown English word costs about 0.5 ms in the default model and 1.6 ms in the large one. Finished words are remembered per thread.

Peak memory of the CLI on 5,000 sentences: English 18 MB, German 14 MB, Persian 33 MB, Arabic 38 MB, Russian with its dictionaries and
context model 82 MB. The lexicons are memory-mapped, so several processes share them.

## Whole sentences

`tools/sentence_cmp.py` runs both engines on every Tatoeba sentence in the
language, 8.8 million sentences in all, so context rules, elision and sandhi
count. Words are aligned one to one and compared after the same collapse.
Where the two disagree, WikiPron decides who is right. Most differences are
words WikiPron cannot settle, such as names, loanwords and notation; the last
two columns count only the words it can. Measured on 2026-11-03, commit 4269d83; later
fixes reduced the right-hand column further on 200k-sentence samples.

```console
uv run tools/sentence_cmp.py de tatoeba/deu.tsv --data data-out
SHOW_ESP=40 uv run tools/sentence_cmp.py de tatoeba/deu.tsv 200000 --data data-out   # list where espeak wins
```

| Language | sentences | words | words that differ | polyg2p right, espeak wrong | espeak right, polyg2p wrong |
|---|---|---|---|---|---|
| English | 2,018,803 | 15,002,702 | 4.35% | 219,339 | 24,973 |
| Spanish | 437,127 | 3,083,117 | 1.24% | 28,195 | 26 |
| Italian | 984,011 | 5,845,851 | 8.24% | 309,296 | 425 |
| German | 773,746 | 5,781,616 | 3.50% | 83,273 | 2,240 |
| French | 721,913 | 5,179,252 | 3.61% | 101,519 | 1,898 |
| Portuguese | 433,944 | 3,048,347 | 1.47% | 21,096 | 634 |
| Polish | 135,463 | 714,336 | 3.94% | 22,597 | 774 |
| Ukrainian | 186,162 | 914,147 | 22.34% | 148,398 | 274 |
| Turkish | 746,747 | 3,712,308 | 0.03% | 54 | 2 |
| Dutch | 199,250 | 1,285,739 | 11.21% | 71,912 | 102 |
| Czech | 89,023 | 457,561 | 2.67% | 9,170 | 1,244 |
| Greek | 42,314 | 243,900 | 4.41% | 5,233 | 635 |
| Romanian | 41,083 | 277,562 | 0.61% | 405 | 21 |
| Hungarian | 437,246 | 2,330,269 | 3.86% | 55,212 | 411 |
| Finnish ⁵ | 152,906 | 750,046 | 3.42% | 1,214 | 13,716 |
| Swedish | 56,357 | 317,717 | 17.94% | 15,350 | 78 |
| Indonesian | 27,927 | 153,974 | 9.41% | 10,917 | 24 |
| Catalan | 10,659 | 76,516 | 6.62% | 1,117 | 211 |

⁵ Finnish writes boundary gemination and nasal assimilation across words
(*tehdä seuraavaksi* → `tˈehdæs sˈeuraavaksi`, *on kaunis* → `oŋ kˈaunis`).
A word-by-word comparison scores these as errors although the sentence is
right: of the 9,270 "espeak right" words on origin/main, 9,250 were this
notation and 20 were word-level differences. On the Finnish branch
(`fix/finnish`, same 152,906-sentence export) the table row reads 1,214 and
13,716; before it read 1,150 and 9,270, with 2.29% of words differing. The
rise is more gemination written in the right place (connegatives, more
infinitives, `-da/-ta` forms), which the isolated-word gold counts as
"espeak right"; word-level differences where espeak is right fell from 20 to
8. Hand-labelled gemination precision rose from 94.0% (141 of 150 events) to 150 of 150, see `docs/results/fi.md`.

Finnish length notation changed after those measurements: every long consonant
is now written with `ː` (`pˈalːo`, not `pˈallo`) and a non-stop boundary
gemination marks the next word's first consonant. The collapsed comparison
against WikiPron is unchanged (99.5% / 99.3%); exact-string agreement with
espeak on the 14,638 top words falls from 96.7% to 81.3% by design, and the
table above (word-by-word against espeak) was measured before the change.

## English specifics

Measured on 2026-12-22, details and development scores in [results/en.md](results/en.md). Each test set is a fifth of its
source, cut by sha256 before scoring and scored once. None of these sets is in the repository or in any training data.

| test set | items | polyg2p | espeak-ng |
|---|---|---|---|
| heteronyms, Wikipedia Homograph Data | 3,173 | **95.2%** | 72.8% |
| heteronyms, LlamaHD | 656 | **92.5%** | 67.7% |
| heteronyms, heteronym-bench | 61 | **86.9%** | 49.2% |
| heteronyms, UD English-EWT, 162 words | 218 | **95.4%** | 81.7% |
| heteronyms, UD English-EWT, 151 more words | 55 | **96.4%** | 72.7% |
| written forms (dates, money, times, ...), PolyNorm en-US | 106 | **85.8%** | 40.6% |
| written forms, NeMo text normalization tests | 97 | **81.4%** | 30.9% |

Words outside the dictionary, 6,000 WikiPron words, mostly names (a development set): polyg2p 47.6% with 14.1% phone errors, espeak-ng
45.5% with 13.8%. So the two are about level on unknown names.

The heteronym model (`en_homograph.g2p`, 2.2 MB, 337 words) is in the wheel. Without the file a heteronym keeps its dictionary
reading.

## Notation agreement with espeak

How close polyg2p is to what espeak-ng writes, for each language and on whole sentences, is on [its own page](espeak-compatibility.md).
