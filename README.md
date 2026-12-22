# polyg2p

Grapheme-to-phoneme conversion for TTS in 61 languages, written in Rust.
It writes espeak-ng's IPA notation, so models trained on espeak phonemes can
switch without retraining. Measured against Wiktionary pronunciations it is at
or above espeak-ng's word accuracy in most languages; the exceptions (Afrikaans
scored with length and stress, Latin on frequency-weighted words) are marked in
the table. It is 35 to 65 times faster for most of them. Apache-2.0,
with no espeak code or data.

```python
from polyg2p import Phonemizer

g2p = Phonemizer()
g2p("I have read the record, and I will record it again.", "en")
# 'aɪ hæv ɹˈɛd ðə ɹˈɛkɚd, ænd aɪ wɪl ɹᵻkˈɔːɹd ɪt ɐɡˈɛn.'
g2p("Die Bundesregierung hat am 3. Oktober entschieden.", "de")
# 'diː bʊndɛsreːɡˈiːrʊŋ hat am dɾˈɪtən ɔktˈoːbɜ ɛnʧˈiːdən.'
g2p("Всё хорошо, дверь закрыта.", "ru")
# 'fsʲˈɵ xərɐʂˈo, dvʲerʲ zɐkrˈɨtə.'
```

## Why

- **Accurate.** On each language's 20,000 most frequent Wiktionary words,
  polyg2p beats espeak-ng in 17 languages and ties it in Turkish and Finnish.
  Italian goes from 87.1% to 99.7%, Greek from 81.0% to 99.3%, Russian from
  62.4% to 98.9%.
- **Context-aware.** Homographs are read from the sentence: *read*, *record*,
  *live*, Russian замо́к / за́мок and все / всё.
  Sandhi, elision and liaison apply across words.
- **Fast.** 400k to 550k sentences per second on a laptop for most languages,
  against about 10k for espeak-ng. The CLI and the batch API use all cores.
- **Drop-in.** Same symbols as espeak-ng: NFD, `ʧ ʤ ʦ ʣ` ligatures, and every
  symbol inside the usual 256-token espeak phoneme vocabulary.
- **Small.** 12 MB of memory for English and 45 MB for Russian with its
  dictionaries and context model. Lexicons are memory-mapped.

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

The English and Russian data are committed with the package, so
`Phonemizer()` works with no arguments.

## Usage

### Python

```python
from polyg2p import Phonemizer, unknown_symbols

g2p = Phonemizer()                       # or Phonemizer(data_dir="data-out") for the lexicon pack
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
echo "La città è bella." | target/release/g2p it --data data-out
target/release/g2p de --data data-out < sentences.txt > phonemes.txt
```

`--text` prints text instead of phonemes: the part of the written-text pass that runs before
words are split. Unit symbols, written abbreviations and numeric dates come back as words where
the language has rules for them, minus signs and some symbols as words, plain numbers stay digits.
It is not everything `g2p` reads out: readings made word by word (English and German
abbreviations, ordinals, clock times) are not in it. The library call is
`polyg2p::text_pass(text, lang)`.

```console
echo "Een oppervlakte van 41 km²." | target/release/g2p nl --text
# Een oppervlakte van 41 vierkante kilometer.
```

One line in, one line out. Piped input runs in parallel and keeps its order.

### Rust

```rust
let g2p = polyg2p::G2p::new(Some(std::path::Path::new("data-out")));
let ipa = g2p.phonemize("Die Bundesregierung hat entschieden.", polyg2p::Lang::De);
```

## Languages

Word accuracy on the 20,000 most frequent Wiktionary words, weighted by
frequency. The "polyg2p" column is what the wheel gives. "With lexicon pack"
adds the optional CC BY-SA lexicons described under [Licensing](#licensing).

| Language | Code | How it works | polyg2p | with lexicon pack | espeak-ng |
|---|---|---|---|---|---|
| English | `en` | CMUdict, optional heteronym model, small transformer for unknown words | **97.9%** | | 96.7% |
| English accents | `en-gb`, `en-au`, `en-nz`, `en-in`, `en-sc`, `en-ie`, `en-ca` | the English engine plus accent rules; `en-gb` adds a Britfone word list ([docs/english-accents.md](docs/english-accents.md)) | not measured on this scale; `en-gb` against a UK dictionary: see the linked page | | |
| Spanish | `es`, `es-419` | rules; `es-419` writes Latin American seseo and yeísmo | **99.5%** | | 99.3% |
| Italian | `it` | rules, stress and vowel-quality statistics | **98.6%** | **99.7%** | 87.1% |
| German | `de` | rules, compound splitting | 96.5% | **98.7%** | 96.5% |
| French | `fr` | rules, exception lexicon, liaison | **99.0%** | | 97.7% |
| Portuguese (Brazil) | `pt` | rules, vowel-quality statistics | **99.6%** | **99.7%** | 96.9% |
| Dutch | `nl` | rules: vowel length, schwa, prefixes | **99.1%** | **99.9%** ¹ | 96.8% |
| Swedish | `sv` | rules, compound splitter, NST lexicon (CC0, in the wheel) | **98.7%** | **99.3%** ¹ | 95.6% |
| Ukrainian | `uk` | rules, stress statistics | **99.3%** | | 79.5% |
| Polish | `pl` | rules | **99.8%** | | 91.5% |
| Czech | `cs` | rules | **99.9%** | | 96.4% |
| Slovak | `sk` | rules | **94.0%** | | 70.4% |
| Estonian | `et` | rules; length and palatalisation not marked in the score | **97.9%** | | 24.1% |
| Latvian | `lv` | rules; tone not marked | **94.2%** | | 73.9% |
| Slovenian | `sl` | rules, optional accented-lexicon data pack and stress tagger | **95.9%** | | 88.9% |
| Danish | `da` | NST lexicon (CC0, in the wheel), lexicon compound splitting, letter rules for the rest ([docs/results/da.md](docs/results/da.md)) | **86.9%** ² | | 49.8% ² |
| Hungarian | `hu` | rules | **99.8%** | | 95.2% |
| Greek | `el` | rules | **99.3%** | | 81.0% |
| Romanian | `ro` | rules | **98.0%** | | 97.8% |
| Catalan (Central) | `ca` | rules, vowel-quality statistics | **93.9%** | | 93.2% |
| Turkish | `tr` | rules | 99.7% | | 99.7% |
| Finnish | `fi` | rules | 99.5% | | 99.5% |
| Indonesian | `id` | rules, e/ə stem table | **99.6%** | | 88.4% |
| Korean | `ko` | rules: Hangul jamo and the standard sound changes ([results](docs/results/ko.md)) | **98.5%** | | 88.2% |
| Japanese | `ja` | Open JTalk front end ported to Rust: morphological analysis over the Open JTalk build of NAIST-jdic (data pack), readings, numbers and counters, accent phrases and accent combination; writes the accent nucleus as `↓` ([results](docs/results/ja.md)) | kana CER 1.05% (JVS kana benchmark); accent: see the linked page | | n/a |
| Vietnamese (Northern) | `vi` | rules: syllable parse, tones as espeak writes them ([results](docs/results/vi.md)) | **99.3%** | | 74.5% |
| Georgian | `ka` | rules: Mkhedruli letter table, final devoicing ([results](docs/results/ka.md)) | **99.95%** (all gold headwords, uniform; no frequency list) | | 86.9% |
| Armenian (Eastern) | `hy` | rules: letter table, initial/final schwa, espeak stress ([results](docs/results/hy.md)) | **84.6%** (all gold headwords, uniform; no frequency list) | | 81.4% |
| Kazakh | `kk` | rules: Cyrillic letter table, espeak stress ([results](docs/results/kk.md)) | 41.6% (1 626 noisy, loan-heavy gold words; weak evidence) | | 35.1% |
| Uzbek (Latin) | `uz` | rules: digraphs, ng/gʻ rules, final stress ([results](docs/results/uz.md)) | unmeasured: 96.1% on a 330-word gold, indicative only | | |
| Azerbaijani | `az` | rules: front/back-sensitive stops, final stress ([results](docs/results/az.md)) | **94.0%** (3 927 gold words, uniform; generous collapse) | | 88.8% |
| Albanian | `sq` | rules: digraphs, schwa, statistical stress ([results](docs/results/sq.md)) | **91.1%** (4 900 gold words, uniform; the earlier 99.1% was a 206-word set) | | 75.8% |
| Tagalog | `tl` | rules: glottal stop, penultimate-stress default ([results](docs/results/tl.md)) | 98.8% phones; stress unmeasured, no espeak voice | | n/a |
| Malay | `ms` | Indonesian rules with Malay numbers and `sy` ([results](docs/results/ms.md)) | **98.3%** | | 95.5% |
| Esperanto | `eo` | rules, penultimate stress ([results](docs/results/eo.md)) | 99.8% on all 41 245 gold words, uniform (the 99.9% on the results page is a 853-word set weighted by English word frequencies) | | 99.8% |
| Latin (classical restored) | `la` | rules; vowel length not scored ([results](docs/results/la.md)) | 96.7% (6 897 gold words, uniform; no vowel length); on 559 top words weighted by wordfreq's Italian fallback list (it has none for Latin) it is 89.6% against espeak's 90.6% | | 95.0% |
| Mongolian (Khalkha) | `mn` | rules: Cyrillic letter table, long vowels ([results](docs/results/mn.md)) | 70.2% (3 270 inconsistent gold words; no espeak voice) | | n/a |
| Belarusian | `be` | rules: consonants, softness, dzekanne; vowels as spelled unless stress is marked ([results](docs/results/be.md)) | 93.3% (6 618 gold words; reading as spelled, akanne not applied) | | 91.9% |
| Luxembourgish | `lb` | rules: digraphs, vowel length, ch/g allophones; no eifeler Regel ([results](docs/results/lb.md)) | 73.7% (3 849 noisy gold words; indicative) | | 66.5% |
| Russian | `ru` | dictionaries, context model ([details](docs/russian.md)) | **98.9%** | | 62.4% |
| Arabic (MSA) | `ar` | char tagger restores the vowel marks, then rules; pausal reading ([details](docs/arabic.md)) | 10.1% without a tagger file (all 14 272 gold words, uniform; they were also the MSA dev set) | **53.1%** with `ar-msa.g2p` | 42.4% |
| Levantine Arabic | `ar-lev`, `ar-lb`, `ar-sy`, `ar-jo`, `ar-ps`, `ar-ps-rural` | the same, with each variety's qāf, ث/ذ, ج, ē/ō and tāʾ marbūṭa ([details](docs/arabic.md)) | not on this scale: SHAMS dev CER 28.0% without a tagger file | SHAMS dev CER 11.8% with `ar-dialect.g2p` and `ar-lex.tsv` | no espeak voice |
| Amharic | `am` | rules: Ge'ez script to IPA ([results](docs/results/am.md)) | not measured on this scale; 6.8% phone error on a 478-word Wiktionary gold, gemination set aside | | |
| Tigrinya | `ti` | rules: Ge'ez script to IPA, Amharic's reading with the Tigrinya rows ([results](docs/results/ti.md)) | not measured on this scale; 2.0% phone error on a locked 415-word Wiktionary test (first version), 0.9% on the dev half after the epenthesis fix, gemination set aside | | |
| Swahili | `sw` | rules: orthography to IPA, penultimate stress ([results](docs/results/sw.md)) | 97.7% (307-word gold, uniform) | | 96.1% |
| Hausa | `ha` | rules: boko orthography to IPA; tone and vowel length not written, not predicted ([results](docs/results/ha.md)) | 99.1% on a 1 857-word gold, uniform, tone/length folded | | no espeak voice |
| Zulu | `zu` | rules: orthography to IPA, clicks, penultimate stress; tone not predicted ([results](docs/results/zu.md)) | 99.4% on a 1 754-word gold, in-sample (96.4% if the click accompaniment must match) | | no espeak voice |
| Xhosa | `xh` | rules: orthography to IPA, clicks, penultimate stress; tone not predicted ([results](docs/results/xh.md)) | 98.6% on an 874-word gold, in-sample | | no espeak voice |
| Afrikaans | `af` | rules: syllable-based vowel quality, prefixes, devoicing ([results](docs/results/af.md)) | 84.6% on 1 961 lower-case gold words, in-sample: parity with espeak (84.2%), not a win; scored with length and stress it is 79.9% against espeak's 81.2% | | 84.2% |
| Kinyarwanda | `rw` | rules: orthography table to IPA; tone and length not written ([results](docs/results/rw.md)) | unmeasured (no gold, no espeak voice) | | no espeak voice |
| Shona | `sn` | rules: orthography table to IPA, penultimate stress assumed ([results](docs/results/sn.md)) | unmeasured (no gold, no espeak voice) | | no espeak voice |
| Oromo | `om` | rules: Qubee to IPA, length, gemination, ejectives, penultimate stress ([results](docs/results/om.md)) | unmeasured against gold (no WikiPron list); stress and length agree with espeak on a 14-word probe | | n/a |
| Hindi | `hi` | rules: Devanagari, schwa deletion ([results](docs/results/hi.md)) | 98.9% in-sample (89.7% on all 30 377 gold words, PER 2.1%) | | 93.3% (73.6%) |
| Marathi | `mr` | rules: Devanagari, right-to-left schwa deletion ([results](docs/results/mr.md)) | 94.5% in-sample (all gold words, uniform) | | 69.0% |
| Nepali | `ne` | rules: Devanagari, final-schwa rule ([results](docs/results/ne.md)) | 71.6% in-sample (narrow gold, uniform) | | 44.0% |
| Bengali | `bn` | rules: inherent-vowel harmony, final / second-syllable deletion ([results](docs/results/bn.md)) | 82.9% in-sample (65.3% on all gold words) | | 68.9% (48.7%) |
| Punjabi | `pa` | rules: Gurmukhi, Chao tone letters, devoicing, addak, nasals ([results](docs/results/pa.md)) | 83.2% in-sample, tone dropped; 79.0% with tone class counted ([results](docs/results/pa.md)) | | 32.1% |
| Gujarati | `gu` | rules: Gujarati script, schwa deletion, flap ડ ([results](docs/results/gu.md)) | 83.7% in-sample (all gold words, uniform) | | 64.6% |
| Tamil | `ta` | rules: Tamil script, stop-voicing rules ([results](docs/results/ta.md)) | 99.4% in-sample (98.1% on all gold words) | | 54.3% (45.5%) |
| Telugu | `te` | rules: Telugu script via the shared Dravidian reader ([results](docs/results/te.md)) | 99.0% in-sample (all gold words, uniform) | | 79.9% |
| Kannada | `kn` | rules: Kannada script via the shared Dravidian reader ([results](docs/results/kn.md)) | 99.4% in-sample (all gold words, uniform) | | 62.8% |
| Malayalam | `ml` | rules: Malayalam script, stop voicing, chandrakkala ([results](docs/results/ml.md)) | 90.3% in-sample (all gold words, uniform) | | 60.1% |
| Sinhala | `si` | rules: Sinhala script, al-lakuna, prenasalised letters ([results](docs/results/si.md)) | 88.1% in-sample on a 378-word gold (indicative only; vowel a/ə not scored) | | 82.0% |

¹ Built from Wiktionary, so scoring on Wiktionary is optimistic. On a
held-out 10% split the Dutch lexicon adds 1.8 points and the Swedish one 3.0.

² Danish: WikiPron `dan_latn_narrow`, a frequency-stratified sample of 1,000 words (250 from each rank band
1-1k, 1k-5k, 5k-20k, >20k), weighted by frequency; stress, stød and length are not scored. Unweighted the
figure is 71.7% (letter rules alone 49.1%). Most remaining differences are notation: the narrow Wiktionary
transcriptions drop schwas into syllabic consonants and write r-vowels differently from the NST lexicon.

Russian is an exact port of [Russian-G2P](https://github.com/maxmelichov/Russian-G2P),
with RUAccent's context models distilled into one 1.5M-parameter model.
`bg`, `hr` and `lt` exist only as placeholder modules (the library returns nothing for them, the command-line tool exits with status 2 and the Python `Phonemizer` raises `ValueError`) and are not counted in the number of languages above.

Hebrew and Yiddish are not part of polyg2p: Hebrew goes through [RenikudPlus](https://github.com/maxmelichov/RenikudPlus) and Yiddish through its own engine. `g2p he` and `g2p yi` exit with a "not supported" error.
Arabic needs a tagger file for the vowels: `ar-dialect.g2p` in the table below is an optional pack, so the wheel alone reads Arabic poorly.
Amharic and Tigrinya gemination is not written in the script and is not predicted. An optional word table (below, `docs/results/am.md`) adds the unwritten long consonants for the words it lists.

[docs/benchmarks.md](docs/benchmarks.md) has every table: all gold words,
8.8 million Tatoeba sentences, unknown English words, memory, and how the
scoring works.

## Speed

20,000 Tatoeba sentences per language piped through the CLI on an Apple M5
laptop, including process start. espeak-ng 1.52 runs through `phonemizer` in
batch mode.

| Language | polyg2p | espeak-ng |
|---|---|---|
| English | **402k sent/s** | 11.3k sent/s |
| German | **549k sent/s** | 8.2k sent/s |
| Spanish | **495k sent/s** | 11.8k sent/s |
| Russian, with the context model | **12.0k sent/s** | 9.6k sent/s |

Russian runs a neural model over the sentence. On aarch64 CPUs with
the dot-product extension it uses an int8 kernel; `POLYG2P_INT8=0` forces f32.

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

- **Numbers** in every language: cardinals, decimals, thousands separators (also written with spaces, `200 000`), a minus sign before a digit (about 50 languages), percent, and the currency signs `$ € £` with or without a space (`₹` in the Indic languages; `¥` only in some; `R$`, `Rp`; Arabic reads numbers and the percent sign, not yet the currency signs). Nine digits written `600 123 456` are read as a phone number, group by group. A number past a
  language's largest scale word is read digit by digit. Native digits (`५`, `৫`, ...) are converted for the Indic
  languages only. zu, xh, rw, sn and om read 0 to 999,999,999 from hand-written grammar tables; their results pages
  list the uncertain forms.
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
- **Tags** in square brackets, such as `[laughs]`, `[clears throat]`, `[S1]`
  or `[pause 0.5]`, pass through unchanged. A tag is at most 40 characters,
  starts with an ASCII letter and holds only ASCII letters, digits, spaces and
  `_ - ' .`; any other text in brackets is read as text.

## Data files

`G2p::new(data_dir)` and `Phonemizer(data_dir=...)` load these when present.

| File | Source | License | In the wheel | Without it |
|---|---|---|---|---|
| `en.lex` | CMUdict, plus 1,153 hand-written entries of our own (`tools/en_fix.tsv`) | BSD-style, Apache-2.0 | yes | English needs it |
| `en.g2p` | trained on CMUdict | BSD-style | yes | unknown words are spelled out |
| `en-large.g2p` | trained on CMUdict | BSD-style | no | `POLYG2P_EN_MODEL=large` uses it |
| `ru_*.lex` | RUAccent dictionaries | Apache-2.0 | yes | stress falls back to suffix rules |
| `da.lex` | NST pronunciation lexicon for Danish (Språkbanken, National Library of Norway), `tools/da_build_lex.py` | CC0 | yes | letter rules (no compound splitting) |
| `ru-ctx.g2p` | distilled from RUAccent | Apache-2.0 | compiled in | |
| `en_homograph.g2p` | trained on Wikipedia Homograph Data, Tatoeba, WordNet (see `LICENCE_NOTES.txt` beside it) | CC BY-SA text, CC BY, WordNet | no | English heteronyms (read, lead, wind, ...) keep their dictionary reading without it; `POLYG2P_EN_HOMOGRAPH=off` ignores the file |
| `sv-nst.lex` | NST Pronunciation Lexicon for Swedish (Språkbanken, National Library of Norway), converted by `tools/sv_nst_lex.py`; names, acronyms and abbreviations left out | CC0 1.0 | yes | Swedish words outside the built-in tables go to the rules and the compound splitter |
| `de.lex` | ipa-dict, Wiktionary | CC BY-SA | no | German uses rules |
| `it.lex`, `nl.lex`, `sv.lex`, `pt.lex` | WikiPron, Wiktionary (`it.lex` also from the stress-marked IPA in the kaikki.org extract, `tools/it_kaikki.py`) | CC BY-SA | no | rules only |
| `uk.lex` | Wiktionary stress marks (kaikki.org extract, `tools/uk_kaikki.py`) + WikiPron | CC BY-SA 4.0 / GFDL | no | stress from endings and word starts |
| `pt-ctx.g2p`, `it-ctx.g2p` | Tatoeba sentences labelled by Stanza models trained on CC BY-SA / CC BY treebanks ([heteronyms](docs/heteronyms.md)) | CC BY-SA chain | no | the word list in `data/hetero_<lang>.tsv` keeps the rules' reading |
| `fi-ctx.g2p` (in `data/`) | free running text labelled by a Stanza Finnish model trained on CC BY-SA treebanks ([heteronyms](docs/heteronyms.md#finnish-boundary-gemination)) | CC BY-SA chain | no | the forms it decides (antaa, käy, tee, halua, ...) keep the dictionary default: no gemination |
| `am-gem.tsv` | hand-marked Amharic gemination lists and Armbruster verb tables (GFF Data Archive), Wiktionary romanisations, CC BY-SA 4.0; heteronym rows from a CC BY 4.0 lexicon | CC BY-SA 4.0 | no | no length marks (`ː`) in Amharic; words not in the table are unchanged |
| `am-verbs.tsv` | verb rules (root list and templates) learnt from the Armbruster verb tables (GFF Data Archive), CC BY-SA 4.0 | CC BY-SA 4.0 | no | unwritten long consonants in the forms of listed verb roots, for words `am-gem.tsv` does not list; none without the file |
| `am-suffix.tsv` (`packs/`) | hand-written suffix rules (plural -očč and its clitics, possessive -aččäw / -aččɨn, conjunction -nna, -ñña, -nnät), no third-party data in the file | Apache-2.0 | yes | unwritten long consonants carried by a suffix, for words `am-gem.tsv` does not list; none without the file |
| `ar-dialect.g2p` | tagger for the vowel marks and the word-dependent consonants of every Arabic code ([docs/arabic.md](docs/arabic.md); attributions in NOTICE) | CC BY-SA 4.0 | no | every Arabic code; without it, `ar-msa.g2p` / `ar-lev.g2p`, or no vowels |
| `ar-lex.tsv` | per-word consonant reflexes for the Arabic dialects (attributions in NOTICE) | CC BY-SA 4.0 | no | the rules' defaults and word lists |
| `ar-lev.g2p` | older Levantine tagger | GPLv2 / CC BY-SA chain | no (superseded by `ar-dialect.g2p`, not in the pack) | the Levantine codes read through `ar-msa.g2p`, or without vowels if that is missing too |
| `ar-msa.g2p` | older MSA tagger | GPLv2 / CC BY-SA chain | no (superseded by `ar-dialect.g2p`, not in the pack) | MSA reads through `ar-lev.g2p`, or without vowels |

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

The code is Apache-2.0. The bundled data is Apache-2.0, BSD-compatible or public domain (CC0: the NST
Danish and Swedish lexicons `da.lex`, `sv-nst.lex`); the CMUdict and NST notices are in `NOTICE`.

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
cargo test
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
