# Usage

## Python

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

The output is NFD, with the ligatures `ʧ ʤ ʦ ʣ`, and every symbol is in the usual vocabulary of 256 espeak symbols.

`<xx>…</xx>` spans switch language inside a sentence. `POLYG2P_DATA` sets the
data folder for every `Phonemizer` and for the `g2p` command when `--data` is not given.

## Command line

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

## Rust

```rust
let g2p = polyg2p::G2p::new(Some(std::path::Path::new("bindings/python/python/polyg2p/data")));
let ipa = g2p.phonemize("Die Bundesregierung hat entschieden.", polyg2p::Lang::De);
```
