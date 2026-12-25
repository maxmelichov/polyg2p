# polyg2p

Grapheme-to-phoneme conversion for TTS in more than 1,600 languages, varieties and scripts, written in Rust.
It writes espeak-ng's IPA notation, so models trained on espeak phonemes can switch without retraining.
On the Wiktionary word lists used while its rules were written, it scores higher than espeak-ng in 57 of the 58 built-in languages with a
comparable score and the same in Esperanto ([table and limits](#word-accuracy)); on single Persian words espeak-ng is ahead. On one core it is 1.2 to 5.6 times faster in 14 of the 18 languages timed. Apache-2.0, with no espeak code or data.

```python
from polyg2p import Phonemizer

g2p = Phonemizer()
g2p("I have read the record, and I will record it again.", "en")
# 'aɪ hæv ɹˈɛd ðə ɹˈɛkɚd, ænd aɪ wɪl ɹᵻkˈɔːɹd ɪt ɐɡˈɛn.'
g2p("Die Bundesregierung hat am 3. Oktober entschieden.", "de")
# 'diː bˈʊndəsreːɡˌiːrʊŋ hat am dɾˈɪtən ɔktˈoːbɜ ɛnʧˈiːdən.'
g2p("Всё хорошо, дверь закрыта.", "ru")
# 'fsʲˈɵ xərɐʂˈo, dvʲerʲ zɐkrˈɨtə.'
```

## Why

- **Accurate.** Italian goes from 87.1% to 98.7% of frequent words against espeak-ng, Greek from 81.0% to 99.3%,
  Russian from 62.4% to 99.0%, Vietnamese from 74.5% to 99.9%. Every score has a page that says how it was measured.
- **Broad.** More than 1,600 languages, varieties and scripts, with a status for each: measured, indicative or unmeasured. Most of the rule
  files are unmeasured: they follow a published description of the spelling, and no reference pronunciations were found to check them.
- **Context-aware.** Homographs are read from the sentence: *read*, *record*,
  *live*, Russian замо́к / за́мок and все / всё.
  Sandhi, elision and liaison apply across words.
- **Fast.** 48,000 to 289,000 sentences per second on one laptop core where no neural model is needed, against 30,000 to 85,000 for
  espeak-ng. Russian, Persian, Urdu and Arabic use a neural model and need 1 to 2.5 ms per sentence. The CLI and the batch API use all cores.
- **Drop-in.** Same symbols as espeak-ng: NFD, `ʧ ʤ ʦ ʣ` ligatures, and every
  symbol inside the usual 256-token espeak phoneme vocabulary.
- **Small.** 18 MB of memory for English, 82 MB for Russian with its dictionaries and context model. Lexicons are memory-mapped.

## Install

Install straight from GitHub. You need a Rust toolchain
([rustup](https://rustup.rs)); uv builds the extension on install.

```console
uv pip install "git+https://github.com/maxmelichov/polyg2p#subdirectory=bindings/python"
```

Or add it to a uv project:

```console
uv add "polyg2p @ git+https://github.com/maxmelichov/polyg2p#subdirectory=bindings/python"
```

The data files of the wheel are committed with the package, so
`Phonemizer()` works with no arguments.

## Usage

### Python

```python
from polyg2p import Phonemizer, unknown_symbols

g2p = Phonemizer()                       # or Phonemizer(data_dir=DIR) for the lexicon pack
g2p("Gracias, [laughs] hasta mañana.", "es-419")
# 'ɡɾˈasjas, [laughs] ˌasta maɲˈana.'
g2p("Hello <es>hola amigo</es> world", "en", tags=True)
# '<en>həlˈoʊ</en><es>ˈola amˈiɣo</es><en>wˈɜːld</en>'
g2p.phonemize_batch(lines, "it")         # all cores, for corpora
unknown_symbols(ipa)                     # [] when every symbol is in the espeak vocabulary
```

`<xx>…</xx>` spans switch language inside a sentence. `POLYG2P_DATA` sets the
data folder for every `Phonemizer` and for the `g2p` command when `--data` is not given.

### Command line

```console
cargo build --release
echo "La città è bella." | target/release/g2p it --data bindings/python/python/polyg2p/data
target/release/g2p de --data bindings/python/python/polyg2p/data < sentences.txt > phonemes.txt
```

`--text` prints the line as it is read out, in words: numbers, signs, units, dates and prices are written
in the form the sentence asks for, and so is every abbreviation that is read as a word (`Dr. Souza` is `Doutor Souza`, `z. B.` is
`zum Beispiel`). What is spelled letter by letter (FBI) and every other word stay as they are. Reading that text again gives the
phonemes of the line itself, so it can go to a program that takes letters. The library call is
`polyg2p::text_pass(text, lang)`.

```console
echo "Een oppervlakte van 41 km²." | target/release/g2p nl --text
# Een oppervlakte van eenenveertig vierkante kilometer.
```

Two groups of languages keep their digits in this form, since the words could not be read back: rule files whose numbers are said in
another language (`numbers = CODE` in the file), and Persian, Dari, Urdu and Deccan, where the words are written without most of
their vowels. Their phonemes do say the numbers.

`--text=digits` (`polyg2p::text_pass_digits`) stops before words are split: units, some of the written abbreviations and
numeric dates come back as words where the language has rules for them, plain numbers stay digits and `%` and
the signs of money may stay.

One line in, one line out. Piped input runs in parallel and keeps its order.

### Rust

```rust
let g2p = polyg2p::G2p::new(Some(std::path::Path::new("bindings/python/python/polyg2p/data")));
let ipa = g2p.phonemize("Die Bundesregierung hat entschieden.", polyg2p::Lang::De);
```

## Languages

polyg2p reads more than 1,600 languages, varieties and scripts in three groups. [docs/writing-systems.md](docs/writing-systems.md) says for each what kind
of writing it has (alphabet, abjad, abugida, syllabary, characters) and how much the reading of a word depends on the sentence.

**Built in.** 75 languages have their own Rust module. The table scores 65 of them.

**Rule files.** 1641 more languages and scripts are plain-text files in `data/rules/` that anyone can read and correct
([format](docs/rule-files.md)). [docs/languages.md](docs/languages.md) lists every one with its score: 187 are measured on at
least 50 test words, 234 have only a small or mixed reference, and 1220 have none, so nobody has checked them.

**Without a comparable word score.** These are scored in other ways on their own pages: [Japanese](docs/results/ja.md) `ja`,
[Thai](docs/results/th.md) `th`, [Lao](docs/results/lo.md) `lo`, [Burmese](docs/results/my.md) `my`, [Khmer](docs/results/km.md) `km`,
[Hakka](docs/results/hak.md) `hak` and [Eastern Min](docs/results/cdo.md) `cdo` in Chinese characters,
[Amharic](docs/results/am.md) `am`, [Tigrinya](docs/results/ti.md) `ti`,
[Oromo](docs/results/om.md) `om`, [Kinyarwanda](docs/results/rw.md) `rw` and [Shona](docs/results/sn.md) `sn`. No reference
pronunciations were found for the last three.

### Word accuracy

Percent of words read exactly like a Wiktionary pronunciation ([WikiPron](https://github.com/CUNY-CL/wikipron)), with the data in the wheel.

- **Frequent words** are the 20,000 most frequent ones, weighted by how often they occur. The column is empty where no frequency list exists.
- **All words** counts every word in the list once, so rare words and names weigh as much as common ones.
- Notation differences are folded the same way for both systems ([how](docs/benchmarks.md#how-words-are-scored)). The folds were made while
  looking at polyg2p's output, so some of the gap is notation, most of all in Danish and Estonian. With
  [one coarse fold for all languages](docs/benchmarks.md#the-same-words-with-one-coarse-fold) polyg2p is ahead in 54, level in Spanish, Finnish and
  Esperanto, and behind in Italian (97.6% against 97.9%). Stress and tone are mostly not part of this score.
- These lists were also used while the rules were written, so they are not held-out tests. The linked pages have the held-out
  scores and the stress and tone scores.
- Outside this table, Persian is mixed: polyg2p is ahead on sentences (86.4% against 74.4% of words) and behind on single words (70.0% against 72.0%).
- Latin and Belarusian have no frequency list of their own. On the few hundred words found in a neighbour's list (Italian, Russian) the two systems are
  level: Latin 97.1% against 97.0% of 559 words, Belarusian 99.9% against 99.7% of 594.
- espeak-ng has no voice for the languages with an empty column. Its Mandarin tones are written differently and were not compared.

| Language | Code | Frequent words | espeak-ng | All words | espeak-ng | Words | Also |
|---|---|---|---|---|---|---|---|
| [English](docs/results/en.md) | `en` | **98.0%** | 96.7% | **69.0%** | 61.8% | 80,995 | `en-gb`, `en-au`, `en-nz`, `en-in`, `en-sc`, `en-ie`, `en-ca` ([accents](docs/english-accents.md)) |
| [Spanish](docs/results/es.md) | `es` | **99.6%** | 99.3% | **97.6%** | 97.1% | 132,191 | `es-419` |
| [Italian](docs/results/it.md) | `it` | **98.7%** | 87.1% | **90.4%** | 89.2% | 82,280 |  |
| [German](docs/results/de.md) | `de` | **98.0%** | 96.5% | **86.7%** | 72.3% | 53,011 |  |
| [French](docs/results/fr.md) | `fr` | **99.1%** | 97.7% | **94.5%** | 89.9% | 85,516 |  |
| [Portuguese](docs/results/pt.md) | `pt` | **99.6%** | 96.9% | **94.7%** | 93.2% | 57,900 | `pt-pt` ([European](docs/results/pt-pt.md)) |
| [Dutch](docs/results/nl.md) | `nl` | **99.1%** | 96.8% | **82.5%** | 67.9% | 45,872 |  |
| [Swedish](docs/results/sv.md) | `sv` | **98.7%** | 95.6% | **83.7%** | 58.5% | 5,082 |  |
| [Norwegian Bokmål](docs/results/nb.md) | `nb` | **93.1%** | 69.4% | **84.2%** | 44.1% | 2,726 |  |
| [Danish](docs/results/da.md) | `da` | **90.0%** | 47.2% | **71.2%** | 10.0% | 7,139 |  |
| [Afrikaans](docs/results/af.md) | `af` |  |  | **86.0%** | 83.4% | 2,076 |  |
| [Luxembourgish](docs/results/lb.md) | `lb` |  |  | **92.1%** | 69.8% | 3,893 |  |
| [Catalan](docs/results/ca.md) | `ca` | **94.1%** | 93.2% | **95.8%** | 92.5% | 42,559 |  |
| [Romanian](docs/results/ro.md) | `ro` | **98.0%** | 97.8% | **98.6%** | 97.3% | 8,978 |  |
| [Latin](docs/results/la.md) | `la` |  |  | **97.9%** | 95.6% | 41,851 |  |
| [Greek](docs/results/el.md) | `el` | **99.3%** | 81.0% | **98.6%** | 93.1% | 19,108 |  |
| [Albanian](docs/results/sq.md) | `sq` |  |  | **91.1%** | 75.8% | 4,900 |  |
| [Russian](docs/russian.md) | `ru` | **99.0%** | 62.4% | **94.5%** | 31.2% | 403,873 |  |
| [Ukrainian](docs/results/uk.md) | `uk` | **99.3%** | 79.5% | **98.9%** | 61.3% | 51,646 |  |
| [Belarusian](docs/results/be.md) | `be` |  |  | **94.6%** | 91.7% | 7,229 |  |
| [Polish](docs/results/pl.md) | `pl` | **99.8%** | 91.5% | **99.0%** | 97.5% | 148,992 |  |
| [Czech](docs/results/cs.md) | `cs` | **99.9%** | 96.4% | **97.9%** | 94.2% | 64,350 |  |
| [Slovak](docs/results/sk.md) | `sk` | **94.5%** | 70.4% | **94.0%** | 72.6% | 15,894 |  |
| [Slovenian](docs/results/sl.md) | `sl` | **97.1%** | 85.7% | **97.4%** | 88.9% | 5,177 |  |
| [Croatian](docs/results/hr.md) | `hr` | **98.9%** | 98.7% | **98.7%** | 96.9% | 26,486 | `bs`, Bosnian: same rules, no score of its own |
| [Serbian](docs/results/sr.md) | `sr` |  |  | **98.9%** | 97.0% | 23,501 |  |
| [Macedonian](docs/results/mk.md) | `mk` | **99.7%** | 91.7% | **99.7%** | 94.6% | 63,024 |  |
| [Bulgarian](docs/results/bg.md) | `bg` | **81.8%** | 76.9% | **84.0%** | 52.9% | 46,174 |  |
| [Lithuanian](docs/results/lt.md) | `lt` | **97.7%** | 78.3% | **92.9%** | 24.7% | 15,302 |  |
| [Latvian](docs/results/lv.md) | `lv` | **95.1%** | 81.9% | **94.6%** | 73.9% | 1,657 |  |
| [Estonian](docs/results/et.md) | `et` |  |  | **98.4%** | 24.2% | 2,773 |  |
| [Finnish](docs/results/fi.md) | `fi` | 99.5% | 99.5% | **99.3%** | 99.2% | 168,814 |  |
| [Hungarian](docs/results/hu.md) | `hu` | **99.8%** | 95.2% | **98.8%** | 91.3% | 64,286 |  |
| [Turkish](docs/results/tr.md) | `tr` | 99.7% | 99.7% | **98.8%** | 98.7% | 11,582 |  |
| [Azerbaijani](docs/results/az.md) | `az` |  |  | **93.7%** | 88.7% | 4,034 |  |
| [Kazakh](docs/results/kk.md) | `kk` |  |  | **75.6%** | 53.1% | 1,736 |  |
| [Uzbek](docs/results/uz.md) | `uz` |  |  | **96.1%** | 39.1% | 330 |  |
| [Mongolian](docs/results/mn.md) | `mn` |  |  | **91.6%** |  | 3,528 |  |
| [Georgian](docs/results/ka.md) | `ka` |  |  | **99.9%** | 86.9% | 20,865 |  |
| [Armenian](docs/results/hy.md) | `hy` |  |  | **95.6%** | 82.1% | 17,736 | `hyw` (Western) |
| [Arabic (MSA)](docs/arabic.md) | `ar` | **93.0%** | 73.3% | **75.0%** | 42.4% | 14,272 | the dialects ([below](#arabic)) |
| [Hindi](docs/results/hi.md) | `hi` | **99.4%** | 93.3% | **96.3%** | 73.6% | 30,377 |  |
| [Marathi](docs/results/mr.md) | `mr` |  |  | **95.9%** | 69.1% | 4,268 |  |
| [Nepali](docs/results/ne.md) | `ne` |  |  | **76.7%** | 44.0% | 2,081 |  |
| [Bengali](docs/results/bn.md) | `bn` | **86.7%** | 69.1% | **73.6%** | 48.7% | 6,520 |  |
| [Punjabi](docs/results/pa.md) | `pa` |  |  | **86.0%** | 32.1% | 1,360 |  |
| [Gujarati](docs/results/gu.md) | `gu` |  |  | **91.8%** | 65.8% | 4,086 |  |
| [Tamil](docs/results/ta.md) | `ta` | **91.5%** | 54.3% | **83.1%** | 45.5% | 10,095 |  |
| [Telugu](docs/results/te.md) | `te` |  |  | **99.3%** | 79.9% | 5,110 |  |
| [Kannada](docs/results/kn.md) | `kn` |  |  | **99.4%** | 62.8% | 1,707 |  |
| [Malayalam](docs/results/ml.md) | `ml` |  |  | **87.1%** | 60.1% | 9,455 |  |
| [Sinhala](docs/results/si.md) | `si` |  |  | **88.1%** | 82.0% | 378 |  |
| [Mandarin](docs/results/zh.md) | `zh` | **98.8%** |  | **94.9%** |  | 147,289 | `zh-tw` |
| [Cantonese](docs/results/yue.md) | `yue` |  |  | **92.4%** | 78.8% | 106,231 |  |
| [Korean](docs/results/ko.md) | `ko` | **99.3%** | 88.2% | **96.0%** | 59.1% | 30,421 |  |
| [Vietnamese](docs/results/vi.md) | `vi` | **99.9%** | 74.5% | **96.6%** | 72.7% | 5,954 | `vi-vn-x-south`, `vi-vn-x-central` |
| [Indonesian](docs/results/id.md) | `id` | **99.6%** | 88.4% | **91.7%** | 78.8% | 17,967 |  |
| [Malay](docs/results/ms.md) | `ms` | **98.3%** | 95.5% | **91.2%** | 78.7% | 4,887 |  |
| [Tagalog](docs/results/tl.md) | `tl` | **99.4%** |  | **94.4%** |  | 25,861 |  |
| [Swahili](docs/results/sw.md) | `sw` |  |  | **97.7%** | 96.1% | 307 |  |
| [Hausa](docs/results/ha.md) | `ha` |  |  | **99.1%** |  | 1,857 |  |
| [Zulu](docs/results/zu.md) | `zu` |  |  | **99.4%** |  | 1,754 |  |
| [Xhosa](docs/results/xh.md) | `xh` |  |  | **98.7%** |  | 874 |  |
| [Esperanto](docs/results/eo.md) | `eo` |  |  | 99.8% | 99.8% | 41,245 |  |

Optional CC BY-SA lexicons ([Licensing](#licensing)) raise five of them (frequent words / all words):

| | wheel | with lexicon |
|---|---|---|
| German `de.lex` | 98.0% / 86.7% | 98.7% / 97.6% |
| Italian `it.lex` | 98.7% / 90.4% | 99.7% / 96.8% |
| Dutch `nl.lex` ¹ | 99.1% / 82.5% | 99.9% / 99.9% |
| Swedish `sv.lex` ¹ | 98.7% / 83.7% | 99.2% / 96.9% |
| Portuguese `pt.lex` | 99.6% / 94.7% | 99.7% / 97.0% |

¹ Built from Wiktionary, so scoring on Wiktionary is optimistic. On a
held-out 10% split the Dutch lexicon adds 1.8 points and the Swedish one 3.0.

Russian is an exact port of [Russian-G2P](https://github.com/maxmelichov/Russian-G2P),
with RUAccent's context models distilled into one 14M-parameter model.

Hebrew and Yiddish are not part of polyg2p: Hebrew goes through [RenikudPlus](https://github.com/maxmelichov/RenikudPlus) and Yiddish through its own engine. `g2p he` and `g2p yi` exit with a "not supported" error.

### Arabic

Arabic is written without most of its vowels. The wheel has a model that restores them for Modern Standard Arabic (`ar`). It also
serves the dialect codes: `ar-lev` (Levantine), `ar-lb`, `ar-sy`, `ar-jo`, `ar-ps`, `ar-ps-rural`, `ar-eg`, `ar-said`, `ar-gulf`, `ar-najd`, `ar-hijz`, `ar-bh`, `ar-om`,
`ar-bdw`, `ar-iq`, `ar-ye`, `ar-sd`, `ar-ma`, `ar-dz`, `ar-tn` and `ar-ly`. Their consonants and stress follow the dialect, but their vowels come from the
standard language: on Levantine speech (SHAMS, development part) 18.4% of characters are wrong. The optional pack `ar-dialect.g2p` was
trained on dialect text; [docs/arabic.md](docs/arabic.md) has its scores.

Long consonants are not written in the Amharic and Tigrinya script. They are predicted for the forms of about 440 Amharic and 540 Tigrinya verb roots ([Amharic](docs/results/am.md), [Tigrinya](docs/results/ti.md));
in nouns they are missing, except for the words of an optional Amharic table (below).

[docs/benchmarks.md](docs/benchmarks.md) has every table: all gold words,
8.8 million Tatoeba sentences, unknown English words, memory, and how the
scoring works.

## Speed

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

On aarch64 CPUs with the dot-product extension the neural models use an int8 kernel; `POLYG2P_INT8=0` forces f32.

The aarch64 kernels (NEON f32 tiles and the int8 `sdot` kernel) round
differently from x86_64, so a default arm64 build phonemizes a few sentences
differently (42 of 200,000 Russian Tatoeba sentences).
Build with `RUSTFLAGS="--cfg polyg2p_portable"` to turn them off and get output
identical to x86_64 on every platform. Russian then runs about 2.5× slower on
arm64:

```console
cd bindings/python && RUSTFLAGS="--cfg polyg2p_portable" maturin build --release -o ../../dist
```

The flag has no effect on other architectures.

## Text normalization

Raw text can go straight in:

- **Numbers** in most languages (449 rule files have no number words yet; [the page of the language](docs/languages.md) says so): cardinals, decimals, thousands separators (also written with spaces, `200 000`), a minus sign before a digit (about 50 languages), percent, and the currency signs `$ € £` with or without a space (`₹` in the Indic languages; `¥` only in some; `R$`, `Rp`). Nine digits written `600 123 456` are read as a phone number, group by group. A number past a
  language's largest scale word is read digit by digit. Native digits (`५`, `৫`, ...) are converted for the Indic
  languages only. zu, xh, rw, sn and om read 0 to 999,999,999 from hand-written grammar tables; their results pages
  list the uncertain forms.
- **Signs, scales, scores, short dates, versions, telephone numbers, file names, web addresses and codes** in the languages with a table in
  `data/signs/` (273): `≥ 18`, `±5`, `1:25 000`, `5–10`, `50 €/kg`, `v2.10.3`, `+39 333 1234567`, `A4`. A date, a score or a time is read as one only
  where the text shows it (`am 15/3`, `won 3:2`); otherwise the two numbers are said (`Müllerstraße 15/3`). Which sign groups thousands is
  in [docs/number-separators.md](docs/number-separators.md).
- **Years, decades, times and dates** in English, German, Spanish, Italian,
  Portuguese and French: `1990s` → nineteen nineties, `14:30 Uhr`,
  `12/03/2021`, `2021-03-12`, `am 3. Oktober` → am dritten Oktober. Danish,
  Swedish and Dutch count the hundreds of 1100 to 1999 (`1959` → nitten hundrede
  og nioghalvtreds, nitton hundra femtionio, negentien honderd negenenvijftig). A span of
  years (`1939–1945`) is read with the word for "to" in English, German, Danish,
  Swedish, Dutch, French, Spanish, Portuguese, Polish, Czech, Slovak, Slovene,
  Estonian, Indonesian and Vietnamese (`1939 bis 1945`). Numeric
  dates (`12.3.2021`) and clock times are also read in Dutch, Swedish, Danish,
  Polish, Czech, Romanian, Turkish, Finnish, Indonesian, Russian, Ukrainian
  and Greek; clock times also in Hungarian. These rules look at the words around the number and leave the text
  alone when the context is unclear.
- **Units** after a number in 51 languages (`src/units/`, plus Finnish in its
  own reader): `5 km`, `20°C`, `3 m²`, `5 m2`, `16 GB`, `100 km/h`, with the
  form the number asks for (pl `2 kilometry`, `5 kilometrów`; sl dual;
  lv, ro, et rules) and, in Swahili, Hausa and Oromo, the unit before the
  number. A range in front of a unit takes the language's word (`5–10 km` →
  fünf bis zehn Kilometer; ko `5~10 km`), and `2×3`, `5x10 cm` are read as a
  product. `1` takes the word the unit's gender asks for in German, French,
  Spanish, Italian and Portuguese (`1 h` → eine Stunde, une heure). One-letter
  symbols are listed only where the letter is not a common word of the
  language, and are refused before an apostrophe or a hyphenated clitic
  (it `2021 l'Italia`, ro `2020 s-a născut`); a few short symbols can still
  coincide with a word (sv `min`). Languages whose numbers must agree with the noun class (zu, xh,
  rw, sn), si and tl have no unit table yet.
- **Ordinals written with digits**: de `3.`, es `1.º`, it `1°`, sv `3:e`,
  ru/uk `1990-х`, `3-го`, `2-га`.
- **Roman numerals** where the text shows they are numbers (en de fr es pt it
  ru pl): `siglo XX`, `XXe siècle`, `w XVI wieku`, `в XX веке`, `Henry VIII`,
  `Louis XIV`, `Chapter IV`, `Section V`. A numeral needs a context word:
  a century or heading word, or a regnal name. A single `I` is the English
  pronoun far more often, so it is read only at the end of a clause
  (`Part I.`), after a capitalized heading word inside a sentence
  (`World War I began`, `Phase I trial`) or between a regnal name and `of`
  (`Henry I of England`); `After the war I went home` and
  `I told Mary I would come` keep the pronoun, and initials
  (`John V. Smith`) stay letters. A numeral this rule does not recognise
  (`Henry I was king`) is left as written.
- **Abbreviations** written with a period: `Dr.`, `z.B.`, `z. B.`, `bzw.`,
  `e.g.`, `p.m.`, `Sr.`, `dott.`, `sig.ra`, `Mme`, `av. J.-C.`; tables also
  for Dutch, Turkish, Danish, Swedish, Russian, Polish, Czech, Slovak, Slovene,
  Latvian, Finnish, Hungarian, Romanian, Ukrainian, Indonesian and Greek. Eras
  are read with or without a space (`f.Kr.`, `f. Kr.`, `př. n. l.`, `до н. е.`).
  A few abbreviations written without a period are read too: Danish `fx`,
  Estonian `nt`, `jne`, `eKr`, Czech and Slovak `cca`, and Vietnamese titles and
  institution names (`TS.`, `TP`, `UBND`). Capital initials before a name
  (`D. H. Lawrence`) stay letters.
- **Letters, acronyms and web addresses**: `la h y la ñ`, `FBI`, `l'ADN`,
  `КГБ`, `ΔΝΤ` → Διεθνές Νομισματικό Ταμείο,
  `www.example.com` → double-u double-u double-u dot example dot com.
- **English inside another language** of the Latin script (not those read by a rule file): a passage of three words or
  more is read as English (`Aku bilang, I don't know what you mean.`), and common words
  and names such as `podcast`, `online`, `E-Mail`, `Spotify` are read as speakers say them
  (`data/names.txt`), also with an ending (`podcastu`).
- **Tags** in square brackets pass through unchanged: sounds and actions
  (`[laughs]`, `[clears throat]`), a few moods (`[excited]`), speakers and
  pauses (`[S1]`, `[speaker 2]`, `[pause 0.5]`) and any word with an underscore
  (`[my_tag]`). Other words in brackets are read: `[the king]`, `[Smith 2020]`.
  The mark of a note after a word is left out: `grew[1]`, `[a]`, `[nb 2]`.
- **HTML** in every text and every language: character references are read as
  their characters (`&amp;`, `&lt;`, `&#39;`, `&nbsp;`), once, so `&amp;lt;` is
  `&lt;`. Tags are left out, a block tag or `<br>` is a pause. An empty line is
  a pause too, a single line break a space. `<tr>`, `<th>`, `<li>`, `<br>` and
  `<hr>` are HTML too, unless each is closed and nothing else in the text is
  HTML: in Python `<tr>Merhaba</tr>` is then Turkish.

## Data files

`G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load these when present.

| File | Source | License | In the wheel | Without it |
|---|---|---|---|---|
| `en.lex` | CMUdict; words it lacks from Moby Pronunciator; hand-written corrections and newer words (`tools/en_fix.tsv`, `tools/en_new.tsv`) | BSD-style, public domain, Apache-2.0 | yes | English needs it |
| medicine names ([docs](docs/en-medicine.md)) | pronunciations printed on US drug labels (openFDA), `tools/en_medicine.py`; endings of generic names written by hand | public domain, CC0 | yes (compiled in) | read like any unknown word |
| `en.g2p` | trained on `en.lex` | BSD-style, public domain | yes | unknown words are spelled out |
| `en-large.g2p` | trained on CMUdict | BSD-style | no | `POLYG2P_EN_MODEL=large` uses it |
| `ru_*.lex` | RUAccent dictionaries | MIT | yes | stress falls back to suffix rules |
| `da.lex` | NST pronunciation lexicon for Danish (Språkbanken, National Library of Norway), `tools/da_build_lex.py` | CC0 | yes | letter rules (no compound splitting) |
| `ru-ctx.g2p` | distilled from RUAccent | MIT | compiled in | |
| `ru-glance.g2p` (in `data/`) | distilled from `ru-ctx.g2p` on sentences of Tatoeba and Wikinews ([docs](docs/russian.md#the-first-look)) | MIT; CC BY 2.0 FR, CC BY 4.0; attribution in NOTICE | compiled in | |
| `es_loans.tsv` (in `data/`) | foreign words in Spanish, written for this project ([rules and sources](docs/results/es.md#foreign-words)) | Apache-2.0 | compiled in | |
| `hak_han.tsv` (in `data/`) | Hakka in Chinese characters: word lists of the Hakka Affairs Council (Taiwan), Hànyǔ fāngyīn zìhuì (1962, lexibank/beidazihui), 廣韻 (tshet-uinh-data); `tools/build_romanised.py` | Open Government Data License 1.0 (Taiwan), CC BY 4.0, CC0; attribution in NOTICE | compiled in | |
| `cdo_han.tsv` (in `data/`) | Eastern Min in Chinese characters: index of the *Dictionary of the Foochow Dialect* (1929, only3km/ciklinbekin), Hànyǔ fāngyīn zìhuì and cíhuì (1962, 1964, lexibank), 廣韻 (tshet-uinh-data); `tools/build_romanised.py` | the index: public domain in the United States, its transcription MIT; CC BY 4.0, CC0; attribution in NOTICE | compiled in | |
| `en_homograph.g2p` | trained on CC BY, CC0 and public-domain sentences ([sources](docs/en_homograph_licence_notes.txt)) | CC BY attribution in NOTICE | yes | English heteronyms (read, lead, wind, ...) keep their dictionary reading; `POLYG2P_EN_HOMOGRAPH=off` ignores the file |
| `sv-nst.lex` | NST Pronunciation Lexicon for Swedish (Språkbanken, National Library of Norway), converted by `tools/sv_nst_lex.py`; names, acronyms and abbreviations left out | CC0 1.0 | yes | Swedish words outside the built-in tables go to the rules and the compound splitter |
| `de-vietor.lex`, `de.l2s` | Viëtor, *Deutsches Aussprachewörterbuch* (1921), and letter-to-sound trees trained on it | CC0 | yes | German uses rules |
| `nb.lex`, `nb.l2s` | NB Uttale, Språkbanken | CC0 | yes | Norwegian uses rules |
| `lb.lex`, `lb.l2s` | Lëtzebuerger Online Dictionnaire | CC0 | yes | Luxembourgish uses rules |
| `af.lex`, `af.l2s` | NCHLT-inlang and Lwazi dictionaries | CC BY 3.0, CC BY 2.5 ZA | yes | Afrikaans uses rules |
| `da.l2s` | letter-to-sound trees trained on the NST lexicon | CC0 | yes | letter rules |
| `zh.lex` | Unihan, jieba, McBopomofo, AISHELL, THCHS-30, OpenCC | Unicode, MIT, Apache-2.0 | yes | Mandarin, Gan, Xiang and Jin need it, Hakka and Eastern Min for text in Chinese characters |
| `yue.lex` | rime-cantonese, HKCanCor, ToJyutping, Unihan, OpenCC | CC BY 4.0, BSD-2, Unicode, Apache-2.0 | yes | Cantonese needs it |
| `fa.g2p` | trained on HomoRich-G2P-Persian and Tatoeba text | CC0, CC BY 2.0 FR | yes | Persian vowels are not restored |
| `fa-read.tsv` | HomoRich-G2P-Persian (`tools/fa_read_words.py`) | CC0 | yes | some Persian words that stand alone are misread |
| `prs-read.tsv` | HomoRich-G2P-Persian, Tajik words of HPLT 2.0 (`tools/tg_words.py`; its CC0 covers the packaging), `ur-read.tsv` (`tools/prs_words.py`); Dari also needs `fa.g2p` | CC0 | yes | Dari has the vowels of Tehran |
| `ur.g2p`, `ur-read.tsv` | trained on Wikidata, IndicCorpV2, Common Voice and HomoRich text; own readings | CC0 | yes | Urdu vowels are not restored |
| `ps.g2p`, `ps-read.tsv` | trained on, and with readings from, the Open Pashto-English Dictionary (Milanova, Bradley, Kreidl) | CC BY 4.0, CC0 | yes | Pashto vowels are not restored |
| `de.lex` | ipa-dict, Wiktionary | CC BY-SA | no | German uses rules |
| `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | WikiPron, Wiktionary (`it.lex` also from the stress-marked IPA in the kaikki.org extract, `tools/it_kaikki.py`) | CC BY-SA | no | rules only |
| `uk.lex` | Wiktionary stress marks (kaikki.org extract, `tools/uk_kaikki.py`) + WikiPron | CC BY-SA 4.0 / GFDL | no | stress from endings and word starts |
| `pt-ctx.g2p`, `it-ctx.g2p` | Tatoeba sentences labelled by Stanza models trained on CC BY-SA / CC BY treebanks ([heteronyms](docs/heteronyms.md)) | CC BY-SA chain | no | the word list in `data/hetero_<lang>.tsv` keeps the rules' reading |
| `fi-ctx.g2p` (in `data/`) | free running text labelled by a Stanza Finnish model trained on CC BY-SA treebanks ([heteronyms](docs/heteronyms.md#finnish-boundary-gemination)) | CC BY-SA chain | no | the forms it decides (antaa, käy, tee, halua, ...) keep the dictionary default: no gemination |
| `am-gem.tsv` | hand-marked Amharic gemination lists and Armbruster verb tables (GFF Data Archive), Wiktionary romanisations, CC BY-SA 4.0; heteronym rows from a CC BY 4.0 lexicon | CC BY-SA 4.0 | no | the long consonants of the listed words, before the built-in verb table (`src/am_verbs.tsv`); without the file the built-in table and the suffix rules remain |
| `am-verbs.tsv` | verb rules (root list and templates) learnt from the Armbruster verb tables (GFF Data Archive), CC BY-SA 4.0 | CC BY-SA 4.0 | no | unwritten long consonants in the forms of listed verb roots, for words `am-gem.tsv` does not list; without the file the built-in verb table |
| `am-suffix.tsv` (`packs/`) | hand-written suffix rules (plural -očč and its clitics, possessive -aččäw / -aččɨn, conjunction -nna, -ñña, -nnät), no third-party data in the file | Apache-2.0 | yes | unwritten long consonants carried by a suffix, for words `am-gem.tsv` does not list; none without the file |
| `ar-dialect.g2p` | tagger for the vowel marks and the word-dependent consonants of every Arabic code ([docs/arabic.md](docs/arabic.md); attributions in NOTICE) | CC BY-SA 4.0 | no | every Arabic code reads through `ar-msa.g2p` |
| `ar-lex.tsv` | per-word consonant reflexes for the Arabic dialects (attributions in NOTICE) | CC BY-SA 4.0 | no | the rules' defaults and word lists |
| `ar-lev.g2p` | older Levantine tagger | GPLv2 / CC BY-SA chain | no (superseded by `ar-dialect.g2p`, not in the pack) | the Levantine codes read through `ar-msa.g2p` |
| `ar-msa.g2p` | own training on UN, CC BY, CC0 and public-domain text, vowel marks from CATT (Apache-2.0) | Apache-2.0 | yes | Arabic vowels are not restored |

Rebuild from the public sources in `sources/`:

```console
uv run tools/build_data.py --out data-out            # English
uv run tools/build_data.py --out data-out --ccbysa   # + Italian, German
uv run tools/sv_nst_lex.py swe030224NST.pron build-data/sv_nst.tsv && target/release/build_lex build-data/sv_nst.tsv data-out/sv-nst.lex
uv run tools/ru_build_lex.py /path/to/Russian-G2P/ru_lexicon data-out
uv run tools/da_build_lex.py /path/to/dan030224NST.pron data-out   # Danish (NST lexicon, CC0; writes data-out/da.lex)
uv run tools/train_g2p.py build-data/en_train.tsv models/en_small --epochs 24 --d 96 --ff 256 --layers 2
uv run tools/bundle_wheel_data.py                    # refresh the data shipped in the package
```

The build is deterministic and reproduces the lexicons byte for byte. Scripts
that need packages declare them inline, so `uv run` installs them.

## Licensing

The code is Apache-2.0. The bundled data is Apache-2.0, MIT, BSD-style, CC BY, Open Government Data License 1.0 of Taiwan (the Hakka word lists) or public domain (CC0); every source and its notice is
in `NOTICE`, which ships with the wheel. CC BY and the Taiwanese licence ask for attribution: keep `NOTICE` when you redistribute the package.

The German, Italian, Ukrainian, Dutch, Swedish and Portuguese lexicons come
from Wiktionary. Its share-alike license does not fit an Apache package, so
they are an optional pack that the wheel leaves out. Without them every
language still works from its rules and hand-written tables, at the "polyg2p"
accuracy in the table above.

The small Italian tables compiled into the crate, `data/it_suffix.tsv` and
`data/it_open.tsv`, hold per-ending counts derived from Wiktionary. Aggregate
statistics are generally not copyrightable. Delete them if you want no
Wiktionary-derived material at all, and Italian falls back to its
hand-written rules.

The British English word list compiled into the crate, `data/en_gb_lex.tsv`,
comes from Britfone (MIT; full notice in `NOTICE`). Britfone's author states
that its transcriptions started from CMUdict and that published dictionaries
were consulted rather than included; polyg2p relies on that statement. An
entry is kept when Wiktionary's UK pronunciations, if they have the word, give
the same form; words they lack are kept on a stress check alone (a check, no
Wiktionary text is copied). Empty the file down to its header line if you
want none of it, and `en-gb` falls back to its rules
([docs/english-accents.md](docs/english-accents.md)).

Japanese needs the Open JTalk dictionary (`open_jtalk_dic_utf_8-1.11`: NAIST-jdic with
Open JTalk's additions, modified BSD; the notice is in `NOTICE`) as `ja-dic/` in the data
directory: `sys.dic`, `unk.dic`, `matrix.bin`, `char.bin`, and the dictionary's `COPYING`
(its licence, which must ship with the pack). It is not in the wheel. Without it, or with a
missing or damaged file, `g2p ja` exits with status 2 and Python raises `RuntimeError`, both
naming the file.

The evaluation scripts call espeak-ng through `phonemizer`, which is GPL. They
are development tools, not part of the package.

## Development

Build and install a local checkout:

```console
uv venv && uv pip install ./bindings/python
cargo test --release
```

```
src/              Rust core: one file per language, lexicon store, transformer, numbers, normalization
bindings/python/  pyo3 extension and the Python router
data/             small tables compiled into the crate
tools/            data build, training, evaluation and benchmark scripts
docs/             benchmarks, Russian, adding a language
```

To add a language, follow [docs/adding-a-language.md](docs/adding-a-language.md).
Measure every change with `uv run tools/eval_acc.py`, on the frequent list and
with `--all`, before keeping it.
