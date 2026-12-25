# polyg2p

Grapheme-to-phoneme conversion for TTS in more than 1,600 languages, varieties and scripts, written in Rust.
It writes espeak-ng's IPA notation, so models trained on espeak phonemes can switch without retraining.
On the Wiktionary word lists used while its rules were written, it scores higher than espeak-ng in 56 of the 58 built-in languages with a
comparable score and the same in Finnish and Esperanto ([table and limits](#accuracy-and-speed)); on single Persian words espeak-ng is ahead. On one core it is faster in 50 of the 57 languages timed, up to 8 times, and level in Punjabi. Apache-2.0, with no espeak code or data.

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

- **Accurate.** Against espeak-ng, Greek goes from 81.0% to 99.3% of frequent words and Russian from 62.4% to 99.0%. Every score has a page that says how it was measured.
- **Broad.** More than 1,600 languages, varieties and scripts, with a status for each: measured, indicative or unmeasured. Most of the rule
  files are unmeasured: they follow a published description of the spelling, and no reference pronunciations were found to check them.
- **Context-aware.** Homographs are read from the sentence: *read*, *record*,
  *live*, Russian замо́к / за́мок and все / всё.
  Sandhi, elision and liaison apply across words.
- **Fast.** English reads at 109,000 sentences per second on one core against 20,000 for espeak-ng, Spanish at 137,000 against 40,000. Russian, Persian,
  Urdu and Arabic use a neural model and are slower than espeak-ng: up to 2.5 ms per sentence. The CLI and the batch API use all cores.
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
<tr><td><a href="docs/arabic.md">Arabic (MSA)</a></td><td><code>ar</code></td><td align="right">14,272</td><td align="right"><b>77.5</b></td><td align="right">42.4</td><td align="right">10.4</td><td align="right">45.9</td><td align="right">4.8</td><td align="right"><b>94.3</b></td><td align="right">73.3</td><td align="right">33.4</td><td align="right">66.3</td><td align="right">19.3</td><td align="right">0.5k</td><td align="right"><b>47k</b></td><td align="right">0.9k</td><td align="right">0.1k</td><td align="right">25k</td></tr>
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
in nouns they are missing, except for the words of an optional Amharic table (below).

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

The frequent words listed in `data/rules/ms-arab.rules` were chosen by looking
at Wiktionary's pairs of Malay spellings. How a single word is spelled is a
fact and generally not copyrightable.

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
