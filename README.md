# polyg2p

polyg2p turns text into phonemes (IPA) for speech synthesis, in more than 1,600 languages, varieties and scripts. It is written in Rust, with a
Python package and a command line tool. The symbols are those of espeak-ng, so a voice trained on espeak phonemes can use it without retraining.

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

## What to expect

- **Accuracy.** Measured on the Wiktionary word lists used while the rules were written, polyg2p scores higher than espeak-ng in 56 of the 58 built-in
  languages with a comparable score, and the same in Finnish and Esperanto. Greek goes from 81.0% to 99.3% of frequent words, Russian from 62.4% to 99.0%.
  On single Persian words espeak-ng is ahead. The [tables](#accuracy-and-speed) link to a page for every
  language that says how it was measured.
- **Speed.** On one core it is faster than espeak-ng in 50 of the 57 languages timed, up to 8 times, and level in Punjabi. English reads at 109,000 sentences per
  second against 20,000. Russian, Persian, Urdu and Arabic run a neural model and are slower than espeak-ng, up to 2.5 ms per sentence.
- **Coverage.** 75 languages have their own Rust code. The others are rule files that follow a published description of the spelling, and for most of them no
  reference pronunciations were found, so nobody has checked them. Every language has a status: measured, indicative or unmeasured.
- **Context.** Words with two readings are decided by the sentence: *read*, *record*, *live*, Russian замо́к / за́мок and все / всё. Sandhi, elision and liaison
  apply across words.
- **Output.** NFD, with the ligatures `ʧ ʤ ʦ ʣ`. Every symbol is in the usual 256-token espeak phoneme vocabulary.
- **Memory.** 18 MB for English, 82 MB for Russian with its dictionaries and context model.

The code is Apache-2.0 and has no code or data from espeak-ng.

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

**Built in.** 75 languages have their own Rust module. The [table](#accuracy-and-speed) scores 64 of them.

**Rule files.** 1646 more languages and scripts are plain-text files in `data/rules/` that anyone can read and correct
([format](docs/rule-files.md)). [docs/languages.md](docs/languages.md) lists every one with its score: 187 are measured on at
least 50 test words, 235 have only a small or mixed reference, and 1224 have none, so nobody has checked them.

**Without a comparable word score.** These are scored in other ways on their own pages: [Japanese](docs/results/ja.md) `ja`,
[Thai](docs/results/th.md) `th`, [Lao](docs/results/lo.md) `lo`, [Burmese](docs/results/my.md) `my`, [Khmer](docs/results/km.md) `km`,
[Hakka](docs/results/hak.md) `hak` and [Eastern Min](docs/results/cdo.md) `cdo` in Chinese characters,
[Amharic](docs/results/am.md) `am`, [Tigrinya](docs/results/ti.md) `ti`,
[Oromo](docs/results/om.md) `om`, [Kinyarwanda](docs/results/rw.md) `rw` and [Shona](docs/results/sn.md) `sn`. No reference
pronunciations were found for the last three.

### Accuracy and speed

Every built-in language with a word list to compare with, polyg2p against four other systems: percent of words read like a Wiktionary pronunciation
([WikiPron](https://github.com/CUNY-CL/wikipron)), and sentences per second on one core of an AMD Ryzen 9 7950X. The best of a row is bold; an empty cell means that
the system does not read the language, or that there is no list or text for it.

<!-- every language -->

<table>
<tr><th rowspan="2">Language</th><th rowspan="2">Code</th><th rowspan="2">Words</th><th colspan="5">All words, % right</th><th colspan="5">Frequent words, % right</th><th colspan="5">Sentences per second</th></tr>
<tr><th>polyg2p</th><th>espeak-ng</th><th>goruut</th><th>gruut</th><th>epitran</th><th>polyg2p</th><th>espeak-ng</th><th>goruut</th><th>gruut</th><th>epitran</th><th>polyg2p</th><th>espeak-ng</th><th>goruut</th><th>gruut</th><th>epitran</th></tr>
<tr><td><a href="docs/results/en.md">English</a></td><td><code>en</code></td><td align="right">80,995</td><td align="right"><b>70.6</b></td><td align="right">61.8</td><td align="right">46.5</td><td align="right">53.9</td><td align="right">37.6</td><td align="right"><b>98.0</b></td><td align="right">96.7</td><td align="right">68.2</td><td align="right">97.4</td><td align="right">76.2</td><td align="right"><b>109k</b></td><td align="right">20k</td><td align="right">1.0k</td><td align="right">1.3k</td><td align="right">0.2k</td></tr>
<tr><td><a href="docs/results/es.md">Spanish</a></td><td><code>es</code></td><td align="right">132,191</td><td align="right"><b>97.6</b></td><td align="right">97.1</td><td align="right">68.5</td><td align="right">95.7</td><td align="right">64.7</td><td align="right"><b>99.6</b></td><td align="right">99.3</td><td align="right">64.9</td><td align="right">99.2</td><td align="right">88.7</td><td align="right"><b>137k</b></td><td align="right">40k</td><td align="right">1.1k</td><td align="right">1.7k</td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/it.md">Italian</a></td><td><code>it</code></td><td align="right">82,280</td><td align="right"><b>91.5</b></td><td align="right">89.2</td><td align="right">59.5</td><td align="right">82.3</td><td align="right">70.3</td><td align="right"><b>99.0</b></td><td align="right">87.1</td><td align="right">71.5</td><td align="right">94.3</td><td align="right">86.4</td><td align="right"><b>57k</b></td><td align="right">33k</td><td align="right">0.9k</td><td align="right">1.0k</td><td align="right">15k</td></tr>
<tr><td><a href="docs/results/de.md">German</a></td><td><code>de</code></td><td align="right">53,011</td><td align="right"><b>88.9</b></td><td align="right">72.3</td><td align="right">42.1</td><td align="right">40.0</td><td align="right">36.6</td><td align="right"><b>98.1</b></td><td align="right">96.6</td><td align="right">61.7</td><td align="right">87.9</td><td align="right">75.3</td><td align="right"><b>28k</b></td><td align="right">25k</td><td align="right">1.1k</td><td align="right">1.6k</td><td align="right">6.6k</td></tr>
<tr><td><a href="docs/results/fr.md">French</a></td><td><code>fr</code></td><td align="right">85,516</td><td align="right"><b>94.5</b></td><td align="right">89.9</td><td align="right">40.4</td><td align="right">90.6</td><td align="right">57.9</td><td align="right"><b>99.1</b></td><td align="right">97.7</td><td align="right">65.5</td><td align="right">98.0</td><td align="right">69.5</td><td align="right"><b>93k</b></td><td align="right">23k</td><td align="right">1.2k</td><td align="right">1.3k</td><td align="right">5.6k</td></tr>
<tr><td><a href="docs/results/pt.md">Portuguese</a></td><td><code>pt</code></td><td align="right">57,900</td><td align="right"><b>94.7</b></td><td align="right">93.2</td><td align="right">34.9</td><td align="right">88.8</td><td align="right">29.3</td><td align="right"><b>99.6</b></td><td align="right">96.9</td><td align="right">52.1</td><td align="right">93.0</td><td align="right">49.4</td><td align="right"><b>81k</b></td><td align="right">24k</td><td align="right">0.9k</td><td align="right">1.9k</td><td align="right">10k</td></tr>
<tr><td><a href="docs/results/nl.md">Dutch</a></td><td><code>nl</code></td><td align="right">45,872</td><td align="right"><b>87.5</b></td><td align="right">69.7</td><td align="right">39.5</td><td align="right">29.4</td><td align="right">23.7</td><td align="right"><b>99.3</b></td><td align="right">96.9</td><td align="right">53.1</td><td align="right">69.7</td><td align="right">60.3</td><td align="right"><b>91k</b></td><td align="right">38k</td><td align="right">1.0k</td><td align="right">0.4k</td><td align="right">15k</td></tr>
<tr><td><a href="docs/results/sv.md">Swedish</a></td><td><code>sv</code></td><td align="right">5,082</td><td align="right"><b>85.3</b></td><td align="right">58.9</td><td align="right">42.0</td><td align="right">21.9</td><td align="right">26.8</td><td align="right"><b>98.8</b></td><td align="right">95.7</td><td align="right">61.2</td><td align="right">72.9</td><td align="right">63.2</td><td align="right"><b>161k</b></td><td align="right">46k</td><td align="right">1.1k</td><td align="right">1.4k</td><td align="right">17k</td></tr>
<tr><td><a href="docs/results/nb.md">Norwegian Bokmål</a></td><td><code>nb</code></td><td align="right">2,726</td><td align="right"><b>86.2</b></td><td align="right">44.8</td><td align="right">43.1</td><td align="right"></td><td align="right"></td><td align="right"><b>93.4</b></td><td align="right">69.4</td><td align="right">65.9</td><td align="right"></td><td align="right"></td><td align="right"><b>63k</b></td><td align="right">48k</td><td align="right">1.3k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/da.md">Danish</a></td><td><code>da</code></td><td align="right">7,139</td><td align="right">86.9</td><td align="right">11.6</td><td align="right"><b>87.4</b></td><td align="right"></td><td align="right"></td><td align="right"><b>89.5</b></td><td align="right">47.9</td><td align="right">81.6</td><td align="right"></td><td align="right"></td><td align="right"><b>59k</b></td><td align="right">9.8k</td><td align="right">0.9k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/af.md">Afrikaans</a></td><td><code>af</code></td><td align="right">2,076</td><td align="right"><b>87.3</b></td><td align="right">84.2</td><td align="right">26.0</td><td align="right"></td><td align="right">0.4</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>93k</b></td><td align="right">25k</td><td align="right">1.4k</td><td align="right"></td><td align="right">17k</td></tr>
<tr><td><a href="docs/results/lb.md">Luxembourgish</a></td><td><code>lb</code></td><td align="right">3,893</td><td align="right"><b>94.7</b></td><td align="right">71.5</td><td align="right">26.5</td><td align="right">91.6</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">49k</td><td align="right"><b>68k</b></td><td align="right">0.9k</td><td align="right">1.9k</td><td align="right"></td></tr>
<tr><td><a href="docs/results/ca.md">Catalan</a></td><td><code>ca</code></td><td align="right">42,559</td><td align="right"><b>95.8</b></td><td align="right">92.5</td><td align="right">4.8</td><td align="right"></td><td align="right">7.6</td><td align="right"><b>94.1</b></td><td align="right">93.2</td><td align="right">28.1</td><td align="right"></td><td align="right">29.8</td><td align="right"><b>123k</b></td><td align="right">26k</td><td align="right">0.7k</td><td align="right"></td><td align="right">10k</td></tr>
<tr><td><a href="docs/results/ro.md">Romanian</a></td><td><code>ro</code></td><td align="right">8,978</td><td align="right">98.7</td><td align="right">97.3</td><td align="right">81.0</td><td align="right"></td><td align="right"><b>98.9</b></td><td align="right"><b>98.1</b></td><td align="right">97.8</td><td align="right">78.9</td><td align="right"></td><td align="right">97.5</td><td align="right"><b>114k</b></td><td align="right">36k</td><td align="right">1.0k</td><td align="right"></td><td align="right">12k</td></tr>
<tr><td><a href="docs/results/la.md">Latin</a></td><td><code>la</code></td><td align="right">41,851</td><td align="right"><b>97.9</b></td><td align="right">95.6</td><td align="right">73.5</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>167k</b></td><td align="right">43k</td><td align="right">0.6k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/el.md">Greek</a></td><td><code>el</code></td><td align="right">19,108</td><td align="right"><b>98.6</b></td><td align="right">93.1</td><td align="right">46.2</td><td align="right"></td><td align="right"></td><td align="right"><b>99.3</b></td><td align="right">81.0</td><td align="right">57.7</td><td align="right"></td><td align="right"></td><td align="right"><b>52k</b></td><td align="right">23k</td><td align="right">1.1k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/sq.md">Albanian</a></td><td><code>sq</code></td><td align="right">4,900</td><td align="right">90.9</td><td align="right">75.8</td><td align="right">79.1</td><td align="right"></td><td align="right"><b>91.1</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>149k</b></td><td align="right">51k</td><td align="right">0.7k</td><td align="right"></td><td align="right">19k</td></tr>
<tr><td><a href="docs/russian.md">Russian</a></td><td><code>ru</code></td><td align="right">403,873</td><td align="right"><b>94.5</b></td><td align="right">31.2</td><td align="right">6.4</td><td align="right">8.2</td><td align="right">7.3</td><td align="right"><b>99.0</b></td><td align="right">62.4</td><td align="right">32.3</td><td align="right">50.0</td><td align="right">47.8</td><td align="right">4.2k</td><td align="right"><b>32k</b></td><td align="right">1.4k</td><td align="right">2.0k</td><td align="right">9.4k</td></tr>
<tr><td><a href="docs/results/uk.md">Ukrainian</a></td><td><code>uk</code></td><td align="right">51,646</td><td align="right"><b>98.9</b></td><td align="right">61.3</td><td align="right">79.0</td><td align="right"></td><td align="right">21.1</td><td align="right"><b>99.3</b></td><td align="right">79.5</td><td align="right">61.3</td><td align="right"></td><td align="right">44.3</td><td align="right"><b>116k</b></td><td align="right">54k</td><td align="right">1.1k</td><td align="right"></td><td align="right">18k</td></tr>
<tr><td><a href="docs/results/be.md">Belarusian</a></td><td><code>be</code></td><td align="right">7,229</td><td align="right"><b>94.6</b></td><td align="right">91.7</td><td align="right">87.3</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>63k</b></td><td align="right">44k</td><td align="right">0.8k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/pl.md">Polish</a></td><td><code>pl</code></td><td align="right">148,992</td><td align="right"><b>99.0</b></td><td align="right">97.5</td><td align="right">95.3</td><td align="right"></td><td align="right">97.5</td><td align="right"><b>99.9</b></td><td align="right">91.5</td><td align="right">79.3</td><td align="right"></td><td align="right">91.6</td><td align="right"><b>130k</b></td><td align="right">39k</td><td align="right">0.9k</td><td align="right"></td><td align="right">12k</td></tr>
<tr><td><a href="docs/results/cs.md">Czech</a></td><td><code>cs</code></td><td align="right">64,350</td><td align="right"><b>97.9</b></td><td align="right">94.2</td><td align="right">78.3</td><td align="right">96.5</td><td align="right">67.1</td><td align="right"><b>99.9</b></td><td align="right">96.4</td><td align="right">83.8</td><td align="right">94.8</td><td align="right">81.5</td><td align="right"><b>86k</b></td><td align="right">53k</td><td align="right">0.5k</td><td align="right">0.6k</td><td align="right">17k</td></tr>
<tr><td><a href="docs/results/sk.md">Slovak</a></td><td><code>sk</code></td><td align="right">15,894</td><td align="right"><b>92.2</b></td><td align="right">72.6</td><td align="right">71.8</td><td align="right"></td><td align="right"></td><td align="right"><b>94.2</b></td><td align="right">70.4</td><td align="right">85.1</td><td align="right"></td><td align="right"></td><td align="right"><b>91k</b></td><td align="right">48k</td><td align="right">0.6k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/sl.md">Slovenian</a></td><td><code>sl</code></td><td align="right">5,177</td><td align="right"><b>98.1</b></td><td align="right">88.9</td><td align="right">23.5</td><td align="right"></td><td align="right">91.6</td><td align="right"><b>97.2</b></td><td align="right">85.7</td><td align="right">68.3</td><td align="right"></td><td align="right">95.6</td><td align="right">41k</td><td align="right"><b>53k</b></td><td align="right">0.8k</td><td align="right"></td><td align="right">19k</td></tr>
<tr><td><a href="docs/results/hr.md">Croatian</a></td><td><code>hr</code></td><td align="right">26,486</td><td align="right"><b>98.7</b></td><td align="right">96.9</td><td align="right">95.7</td><td align="right"></td><td align="right">98.6</td><td align="right"><b>98.9</b></td><td align="right">98.7</td><td align="right">85.6</td><td align="right"></td><td align="right"><b>98.9</b></td><td align="right"><b>117k</b></td><td align="right">45k</td><td align="right">0.8k</td><td align="right"></td><td align="right">22k</td></tr>
<tr><td><a href="docs/results/sr.md">Serbian</a></td><td><code>sr</code></td><td align="right">23,501</td><td align="right"><b>98.9</b></td><td align="right">97.0</td><td align="right">97.9</td><td align="right"></td><td align="right">75.7</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>97k</b></td><td align="right">44k</td><td align="right">0.9k</td><td align="right"></td><td align="right">18k</td></tr>
<tr><td><a href="docs/results/mk.md">Macedonian</a></td><td><code>mk</code></td><td align="right">63,024</td><td align="right"><b>99.7</b></td><td align="right">94.6</td><td align="right">96.7</td><td align="right"></td><td align="right"></td><td align="right"><b>99.7</b></td><td align="right">91.7</td><td align="right">86.1</td><td align="right"></td><td align="right"></td><td align="right"><b>155k</b></td><td align="right">45k</td><td align="right">1.4k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/bg.md">Bulgarian</a></td><td><code>bg</code></td><td align="right">46,174</td><td align="right"><b>89.0</b></td><td align="right">52.9</td><td align="right">64.1</td><td align="right"></td><td align="right"></td><td align="right"><b>83.0</b></td><td align="right">76.9</td><td align="right">73.0</td><td align="right"></td><td align="right"></td><td align="right"><b>115k</b></td><td align="right">45k</td><td align="right">1.6k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/lt.md">Lithuanian</a></td><td><code>lt</code></td><td align="right">15,302</td><td align="right"><b>92.9</b></td><td align="right">24.7</td><td align="right">66.9</td><td align="right"></td><td align="right">41.8</td><td align="right"><b>97.7</b></td><td align="right">78.3</td><td align="right">65.2</td><td align="right"></td><td align="right">89.8</td><td align="right">19k</td><td align="right"><b>52k</b></td><td align="right">0.6k</td><td align="right"></td><td align="right">11k</td></tr>
<tr><td><a href="docs/results/lv.md">Latvian</a></td><td><code>lv</code></td><td align="right">1,657</td><td align="right"><b>92.7</b></td><td align="right">73.9</td><td align="right">81.7</td><td align="right"></td><td align="right">89.3</td><td align="right">93.6</td><td align="right">81.9</td><td align="right">77.7</td><td align="right"></td><td align="right"><b>93.9</b></td><td align="right"><b>81k</b></td><td align="right">37k</td><td align="right">0.7k</td><td align="right"></td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/et.md">Estonian</a></td><td><code>et</code></td><td align="right">2,773</td><td align="right"><b>99.0</b></td><td align="right">24.2</td><td align="right">92.4</td><td align="right"></td><td align="right">56.2</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>171k</b></td><td align="right">54k</td><td align="right">0.7k</td><td align="right"></td><td align="right">19k</td></tr>
<tr><td><a href="docs/results/fi.md">Finnish</a></td><td><code>fi</code></td><td align="right">168,814</td><td align="right"><b>99.2</b></td><td align="right"><b>99.2</b></td><td align="right">65.8</td><td align="right"></td><td align="right">37.7</td><td align="right"><b>99.5</b></td><td align="right"><b>99.5</b></td><td align="right">65.5</td><td align="right"></td><td align="right">63.5</td><td align="right"><b>70k</b></td><td align="right">50k</td><td align="right">0.6k</td><td align="right"></td><td align="right">14k</td></tr>
<tr><td><a href="docs/results/hu.md">Hungarian</a></td><td><code>hu</code></td><td align="right">64,286</td><td align="right"><b>98.8</b></td><td align="right">91.3</td><td align="right">82.6</td><td align="right"></td><td align="right">88.1</td><td align="right"><b>99.8</b></td><td align="right">95.2</td><td align="right">66.5</td><td align="right"></td><td align="right">92.1</td><td align="right"><b>119k</b></td><td align="right">17k</td><td align="right">1.0k</td><td align="right"></td><td align="right">14k</td></tr>
<tr><td><a href="docs/results/tr.md">Turkish</a></td><td><code>tr</code></td><td align="right">11,582</td><td align="right"><b>98.8</b></td><td align="right">98.7</td><td align="right">67.6</td><td align="right"></td><td align="right">96.5</td><td align="right"><b>99.7</b></td><td align="right"><b>99.7</b></td><td align="right">60.9</td><td align="right"></td><td align="right">99.6</td><td align="right"><b>74k</b></td><td align="right">44k</td><td align="right">0.9k</td><td align="right"></td><td align="right">19k</td></tr>
<tr><td><a href="docs/results/az.md">Azerbaijani</a></td><td><code>az</code></td><td align="right">4,034</td><td align="right"><b>93.7</b></td><td align="right">88.7</td><td align="right">89.8</td><td align="right"></td><td align="right">80.0</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>90k</b></td><td align="right">56k</td><td align="right">0.6k</td><td align="right"></td><td align="right">19k</td></tr>
<tr><td><a href="docs/results/kk.md">Kazakh</a></td><td><code>kk</code></td><td align="right">1,736</td><td align="right"><b>88.0</b></td><td align="right">57.5</td><td align="right">80.3</td><td align="right"></td><td align="right">41.9</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">34k</td><td align="right"><b>38k</b></td><td align="right">0.4k</td><td align="right"></td><td align="right">8.5k</td></tr>
<tr><td><a href="docs/results/uz.md">Uzbek</a></td><td><code>uz</code></td><td align="right">330</td><td align="right"><b>95.2</b></td><td align="right">39.1</td><td align="right">43.9</td><td align="right"></td><td align="right"><b>95.2</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>97k</b></td><td align="right">52k</td><td align="right">0.6k</td><td align="right"></td><td align="right">25k</td></tr>
<tr><td><a href="docs/results/mn.md">Mongolian</a></td><td><code>mn</code></td><td align="right">3,528</td><td align="right"><b>91.6</b></td><td align="right"></td><td align="right">65.1</td><td align="right"></td><td align="right">85.8</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>31k</b></td><td align="right"></td><td align="right">0.7k</td><td align="right"></td><td align="right">18k</td></tr>
<tr><td><a href="docs/results/ka.md">Georgian</a></td><td><code>ka</code></td><td align="right">20,865</td><td align="right"><b>99.9</b></td><td align="right">86.9</td><td align="right">96.7</td><td align="right"></td><td align="right">4.8</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>165k</b></td><td align="right">62k</td><td align="right">0.8k</td><td align="right"></td><td align="right">24k</td></tr>
<tr><td><a href="docs/results/hy.md">Armenian</a></td><td><code>hy</code></td><td align="right">17,736</td><td align="right"><b>95.6</b></td><td align="right">82.1</td><td align="right">9.3</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>61k</b></td><td align="right">56k</td><td align="right">0.9k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/arabic.md">Arabic (MSA)</a></td><td><code>ar</code></td><td align="right">14,272</td><td align="right"><b>78.4</b></td><td align="right">42.4</td><td align="right">10.4</td><td align="right">45.9</td><td align="right">4.8</td><td align="right"><b>96.0</b></td><td align="right">73.3</td><td align="right">33.4</td><td align="right">66.3</td><td align="right">19.3</td><td align="right">0.5k</td><td align="right"><b>47k</b></td><td align="right">0.9k</td><td align="right">0.1k</td><td align="right">25k</td></tr>
<tr><td><a href="docs/results/hi.md">Hindi</a></td><td><code>hi</code></td><td align="right">30,377</td><td align="right"><b>94.2</b></td><td align="right">73.6</td><td align="right">27.7</td><td align="right"></td><td align="right">58.1</td><td align="right"><b>98.3</b></td><td align="right">93.3</td><td align="right">47.5</td><td align="right"></td><td align="right">74.1</td><td align="right"><b>144k</b></td><td align="right">45k</td><td align="right">1.2k</td><td align="right"></td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/mr.md">Marathi</a></td><td><code>mr</code></td><td align="right">4,268</td><td align="right"><b>95.5</b></td><td align="right">69.1</td><td align="right">30.2</td><td align="right"></td><td align="right">59.3</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>183k</b></td><td align="right">46k</td><td align="right">1.1k</td><td align="right"></td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/ne.md">Nepali</a></td><td><code>ne</code></td><td align="right">2,081</td><td align="right">85.3</td><td align="right">44.7</td><td align="right"><b>87.8</b></td><td align="right"></td><td align="right">73.3</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>90k</b></td><td align="right">15k</td><td align="right">0.8k</td><td align="right"></td><td align="right">15k</td></tr>
<tr><td><a href="docs/results/bn.md">Bengali</a></td><td><code>bn</code></td><td align="right">6,520</td><td align="right"><b>76.8</b></td><td align="right">50.8</td><td align="right">53.4</td><td align="right"></td><td align="right">30.0</td><td align="right"><b>88.7</b></td><td align="right">73.0</td><td align="right">67.5</td><td align="right"></td><td align="right">50.2</td><td align="right"><b>64k</b></td><td align="right">38k</td><td align="right">0.6k</td><td align="right"></td><td align="right">8.1k</td></tr>
<tr><td><a href="docs/results/pa.md">Punjabi</a></td><td><code>pa</code></td><td align="right">1,360</td><td align="right"><b>89.5</b></td><td align="right">32.8</td><td align="right">26.8</td><td align="right"></td><td align="right">69.0</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">35k</td><td align="right"><b>35k</b></td><td align="right">1.1k</td><td align="right"></td><td align="right">11k</td></tr>
<tr><td><a href="docs/results/gu.md">Gujarati</a></td><td><code>gu</code></td><td align="right">4,086</td><td align="right"><b>91.9</b></td><td align="right">65.8</td><td align="right">51.4</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/ta.md">Tamil</a></td><td><code>ta</code></td><td align="right">10,095</td><td align="right"><b>80.3</b></td><td align="right">45.5</td><td align="right">29.5</td><td align="right"></td><td align="right">43.7</td><td align="right"><b>84.9</b></td><td align="right">54.3</td><td align="right">32.1</td><td align="right"></td><td align="right">53.6</td><td align="right"><b>64k</b></td><td align="right">7.9k</td><td align="right">0.9k</td><td align="right"></td><td align="right">14k</td></tr>
<tr><td><a href="docs/results/te.md">Telugu</a></td><td><code>te</code></td><td align="right">5,110</td><td align="right"><b>99.3</b></td><td align="right">79.9</td><td align="right">31.1</td><td align="right"></td><td align="right">59.5</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>122k</b></td><td align="right">51k</td><td align="right">0.7k</td><td align="right"></td><td align="right">15k</td></tr>
<tr><td><a href="docs/results/kn.md">Kannada</a></td><td><code>kn</code></td><td align="right">1,707</td><td align="right"><b>99.4</b></td><td align="right">62.8</td><td align="right">85.5</td><td align="right"></td><td align="right">83.9</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>55k</b></td><td align="right">51k</td><td align="right">0.6k</td><td align="right"></td><td align="right">14k</td></tr>
<tr><td><a href="docs/results/ml.md">Malayalam</a></td><td><code>ml</code></td><td align="right">9,455</td><td align="right"><b>87.4</b></td><td align="right">60.1</td><td align="right">12.9</td><td align="right"></td><td align="right">48.1</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>71k</b></td><td align="right">41k</td><td align="right">1.0k</td><td align="right"></td><td align="right">11k</td></tr>
<tr><td><a href="docs/results/si.md">Sinhala</a></td><td><code>si</code></td><td align="right">378</td><td align="right">93.7</td><td align="right">88.1</td><td align="right">78.0</td><td align="right"></td><td align="right"><b>95.2</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/zh.md">Mandarin</a></td><td><code>zh</code></td><td align="right">147,267</td><td align="right">94.9</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">98.8</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>117k</b></td><td align="right">21k</td><td align="right">0.1k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/yue.md">Cantonese</a></td><td><code>yue</code></td><td align="right">106,231</td><td align="right"><b>92.4</b></td><td align="right">78.8</td><td align="right">54.7</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>16k</b></td><td align="right">8.4k</td><td align="right">0.1k</td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/ko.md">Korean</a></td><td><code>ko</code></td><td align="right">30,421</td><td align="right"><b>96.0</b></td><td align="right">59.1</td><td align="right">67.3</td><td align="right"></td><td align="right">80.9</td><td align="right"><b>99.3</b></td><td align="right">88.2</td><td align="right">61.2</td><td align="right"></td><td align="right">93.8</td><td align="right"><b>95k</b></td><td align="right">53k</td><td align="right">0.7k</td><td align="right"></td><td align="right">8.1k</td></tr>
<tr><td><a href="docs/results/vi.md">Vietnamese</a></td><td><code>vi</code></td><td align="right">5,954</td><td align="right"><b>96.6</b></td><td align="right">72.7</td><td align="right">21.1</td><td align="right"></td><td align="right">0.0</td><td align="right"><b>99.9</b></td><td align="right">74.5</td><td align="right">17.6</td><td align="right"></td><td align="right">0.0</td><td align="right"><b>47k</b></td><td align="right">27k</td><td align="right">1.2k</td><td align="right"></td><td align="right">7.9k</td></tr>
<tr><td><a href="docs/results/id.md">Indonesian</a></td><td><code>id</code></td><td align="right">17,967</td><td align="right"><b>91.6</b></td><td align="right">78.8</td><td align="right">65.4</td><td align="right"></td><td align="right">68.3</td><td align="right"><b>99.6</b></td><td align="right">88.4</td><td align="right">72.1</td><td align="right"></td><td align="right">87.4</td><td align="right"><b>166k</b></td><td align="right">50k</td><td align="right">1.3k</td><td align="right"></td><td align="right">18k</td></tr>
<tr><td><a href="docs/results/ms.md">Malay</a></td><td><code>ms</code></td><td align="right">4,887</td><td align="right"><b>91.3</b></td><td align="right">78.7</td><td align="right">54.9</td><td align="right"></td><td align="right">61.5</td><td align="right"><b>98.5</b></td><td align="right">95.5</td><td align="right">68.6</td><td align="right"></td><td align="right">75.3</td><td align="right"><b>63k</b></td><td align="right">34k</td><td align="right">1.6k</td><td align="right"></td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/tl.md">Tagalog</a></td><td><code>tl</code></td><td align="right">25,861</td><td align="right"><b>94.3</b></td><td align="right"></td><td align="right">62.1</td><td align="right"></td><td align="right">83.6</td><td align="right"><b>99.2</b></td><td align="right"></td><td align="right">81.9</td><td align="right"></td><td align="right">89.5</td><td align="right"><b>120k</b></td><td align="right"></td><td align="right">0.8k</td><td align="right"></td><td align="right">6.3k</td></tr>
<tr><td><a href="docs/results/sw.md">Swahili</a></td><td><code>sw</code></td><td align="right">307</td><td align="right">97.4</td><td align="right">96.1</td><td align="right">73.9</td><td align="right">92.5</td><td align="right"><b>98.0</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>148k</b></td><td align="right">42k</td><td align="right">1.1k</td><td align="right">1.5k</td><td align="right">11k</td></tr>
<tr><td><a href="docs/results/ha.md">Hausa</a></td><td><code>ha</code></td><td align="right">1,857</td><td align="right"><b>99.1</b></td><td align="right"></td><td align="right">50.1</td><td align="right"></td><td align="right">80.0</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>161k</b></td><td align="right"></td><td align="right">0.6k</td><td align="right"></td><td align="right">13k</td></tr>
<tr><td><a href="docs/results/zu.md">Zulu</a></td><td><code>zu</code></td><td align="right">1,754</td><td align="right">99.3</td><td align="right"></td><td align="right"><b>99.4</b></td><td align="right"></td><td align="right">91.0</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td></tr>
<tr><td><a href="docs/results/xh.md">Xhosa</a></td><td><code>xh</code></td><td align="right">874</td><td align="right"><b>98.7</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">83.6</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>113k</b></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right">21k</td></tr>
<tr><td><a href="docs/results/eo.md">Esperanto</a></td><td><code>eo</code></td><td align="right">41,245</td><td align="right"><b>99.8</b></td><td align="right"><b>99.8</b></td><td align="right">97.1</td><td align="right"></td><td align="right">99.7</td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"></td><td align="right"><b>188k</b></td><td align="right">40k</td><td align="right">1.1k</td><td align="right"></td><td align="right">13k</td></tr>
</table>

<!-- /every language -->

English has two more systems, and here the wrong sounds per 100 sounds are in brackets:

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

How to read them ([docs/benchmarks.md](docs/benchmarks.md) has the details, the wrong sounds for every language, and how to measure it all again):

- **All words** counts every word of the list once, so rare words and names weigh as much as common ones. **Frequent words** are up to 20,000 of the most frequent
  ones, weighted by how often they occur.
- Notation differences are folded before comparing. The folds of this table were written while looking at polyg2p's output, so a part of the gap is notation, most of
  all in Danish and Estonian. One coarse fold for all systems gives the others more first places. Languages in which polyg2p is first, alone or level:

<!-- first places -->

| | The language's own fold | One coarse fold for all |
|---|---|---|
| All words | 56 of 63 | 38 of 64 |
| Frequent words | 35 of 36 | 27 of 37 |

<!-- /first places -->

- The lists were also used while the rules were written, so they are not held-out tests. The linked pages have the held-out scores and the scores of stress
  and tone, which mostly do not count here.
- Outside this table, Persian is mixed: polyg2p is ahead of espeak-ng on sentences (86.4% against 74.4% of words) and behind on single words (70.0% against 72.0%).
- **Varieties** without a row of their own: English `en-gb`, `en-au`, `en-nz`, `en-in`, `en-sc`, `en-ie`, `en-ca` ([accents](docs/english-accents.md)), Spanish
  `es-419`, Portuguese `pt-pt` ([European](docs/results/pt-pt.md)), Bosnian `bs` (the rules of Croatian), Western Armenian `hyw`, Mandarin of Taiwan `zh-tw`,
  Vietnamese `vi-vn-x-south` and `vi-vn-x-central`, and the Arabic dialects ([below](#arabic)).

Optional CC BY-SA lexicons ([Licensing](#licensing)) raise five of them (frequent words / all words):

| | wheel | with lexicon |
|---|---|---|
| German `de.lex` | 98.1% / 88.9% | 98.7% / 97.6% |
| Italian `it.lex` | 99.0% / 91.5% | 99.7% / 97.1% |
| Dutch `nl.lex` ¹ | 99.3% / 87.5% | 99.9% / 99.9% ² |
| Swedish `sv.lex` ¹ | 98.8% / 85.3% | 99.2% / 96.9% ² |
| Portuguese `pt.lex` | 99.6% / 94.7% | 99.7% / 97.0% ² |

¹ Built from Wiktionary, so scoring on Wiktionary is optimistic. On a
held-out 10% split the Dutch lexicon adds 1.8 points and the Swedish one 3.0.
² Measured on 2026-12-22, the rest of the table on 2026-12-25.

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
in nouns they are missing, except for the words of an optional Amharic table ([data files](#data-files)).

## Speed

The table [above](#accuracy-and-speed) is for one core. The CLI and the batch API use all cores: 176,000 to 481,000 sentences per second on a laptop with ten, where no model runs
([Apple M5](docs/benchmarks.md#an-apple-m5-laptop-one-core-and-ten)). Russian, Persian, Urdu and Arabic run a neural model over the sentence and are much slower than
espeak-ng, about 400 to 4,000 sentences per second on one core; that is far below the cost of speech synthesis. Lithuanian, Luxembourgish, Slovenian and
Kazakh are slower than espeak-ng too; the slowest of them still reads 19,000 sentences per second.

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

Raw text can go straight in. [docs/text-normalization.md](docs/text-normalization.md) says which languages read what, and where the rules leave the text alone.

| Written | Read as |
|---|---|
| `am 3. Oktober` (de) | am dritten Oktober |
| `1939–1945` (de) | the two years with *bis* between them |
| `2 km`, `5 km` (pl) | dwa kilometry, pięć kilometrów |
| `Louis XIV`, `Chapter IV` | the number, not the letters |
| `z. B.`, `e.g.`, `av. J.-C.` | the words they stand for |
| `www.example.com` | double-u double-u double-u dot example dot com |
| `50 €/kg`, `±5`, `v2.10.3` | the signs in words, in 273 languages |
| `Aku bilang, I don't know what you mean.` | the English passage as English |
| `[laughs]`, `[pause 0.5]`, `[my_tag]` | passed through unchanged |
| `&amp;`, `<br>` | HTML is decoded, tags are left out |

449 rule files have no number words yet; [the page of the language](docs/languages.md) says so.

## Data files

The wheel has everything it needs except Japanese, which reads through the Open JTalk dictionary (NAIST-jdic with Open JTalk's additions,
modified BSD; the notice is in `NOTICE`). Put `open_jtalk_dic_utf_8-1.11` as `ja-dic/` in the data
directory: `sys.dic`, `unk.dic`, `matrix.bin`, `char.bin` and the dictionary's `COPYING` (its licence, which must ship with it). Without it, or with a missing or damaged file,
`g2p ja` exits with status 2 and Python raises `RuntimeError`, both naming the file.

These optional files are not in the wheel, because their licence is share-alike. `G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load them when present:

| File | What it adds |
|---|---|
| `de.lex`, `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | word lists; the [table above](#accuracy-and-speed) has the gain |
| `uk.lex` | the stress of Ukrainian words |
| `pt-ctx.g2p`, `it-ctx.g2p`, `fi-ctx.g2p` | words that the sentence decides ([heteronyms](docs/heteronyms.md)) |
| `ar-dialect.g2p`, `ar-lex.tsv` | vowels and consonants of the Arabic dialects ([Arabic](docs/arabic.md)) |
| `am-gem.tsv`, `am-verbs.tsv` | long consonants of Amharic |

[docs/data-files.md](docs/data-files.md) lists every file with its source and licence, and says how to rebuild them.

## Licensing

The code is Apache-2.0. The bundled data is Apache-2.0, MIT, BSD-style, CC BY, Open Government Data License 1.0 of Taiwan (the Hakka word lists) or public domain (CC0); every source and its notice is
in `NOTICE`, which ships with the wheel. CC BY and the Taiwanese licence ask for attribution: keep `NOTICE` when you redistribute the package.

The German, Italian, Ukrainian, Dutch, Swedish and Portuguese lexicons come
from Wiktionary. Its share-alike license does not fit an Apache package, so
they are an optional pack that the wheel leaves out. Without them every
language still works from its rules and hand-written tables, at the "polyg2p"
accuracy in the table above.

[docs/data-files.md](docs/data-files.md#facts-taken-from-other-sources) says what a few small tables took from Wiktionary and Britfone, and how to leave it out.

The dictionary for Japanese is a separate download under a modified BSD licence ([data files](#data-files)).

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
