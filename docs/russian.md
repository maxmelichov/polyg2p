# Russian

The Russian engine is an exact port of
[Russian-G2P](https://github.com/maxmelichov/Russian-G2P): Moscow-norm rules,
stress from tiered dictionaries, and a context model for the words a
dictionary cannot decide. Latin-script words inside Russian text go to the
English engine.

## Port fidelity

Without context models, the Rust port gives output identical to the Python
original on:

| test set | size |
|---|---|
| gold words | 845 |
| synthetic words | 555k |
| sentences | 28.8k |

It is about 25× faster per word. The 3.19M-form stress dictionary is
memory-mapped instead of taking about 1.5 GB of RAM.

## Homographs and ё

Homograph stress (замо́к / за́мок, цепи́, стены́) and е/ё (все / всё, чем / чём)
need the sentence. Russian-G2P uses RUAccent's two ONNX models for this, a
351 MB BERT and a 14 MB tagger. polyg2p replaces both with one
14M-parameter character-level student, `ru-ctx.g2p`, distilled from them.

Training data is 454k sentences that contain a homograph: Tatoeba, plus
Leipzig news, web and Wikipedia sentences chosen for the rarer homographs.
Sentences whose writer spelled всё / чём / нём with ё are also trained in a
copy where every ё is written е, so the student restores ё in text that omits
it. Teacher labels come from `tools/ru_distill.py`; training is
`tools/train_ru.py`.

Agreement with the teacher pipeline on held-out sentences:

| held-out set | homograph decisions | sentences identical |
|---|---|---|
| 5,000 Tatoeba sentences | **96.1%** (dictionary's first candidate: 48.9%) | 95.1% |
| 2,000 news and Wikipedia sentences | 90.5% | |
| the Tatoeba set with every ё rewritten as е | | 89.0% |

Stressed-ё words on the Tatoeba set: 98.4%.

The student expects a sentence-final stop, so a line without one (`уже`, `Она уже ушла`) is given
to it with a final `.`: the bare line then reads its homographs as the stopped one does.

## Stress exceptions

`data/ru_stress_exceptions.tsv` is compiled into the crate and checked before the lexicon tiers. It lists
context-free forms that the dictionary tiers or the context student get wrong, for example the past tense of
*быть* (была́) and the *-ла* past of *понять*, *поднять*, *принять* (поняла́, подняла́, приняла́, принялась́), where the
lexicon also lists a first-syllable variant and the student picks it. Each row is kept only if OpenRussian and
the Wiktionary extraction (kaikki.org), both Zaliznyak-based, agree on a single stress. Real homographs are
not listed. Because the table is built in, it applies with no data folder too.

Without the data folder every polysyllable gets the suffix guess, so stress is wrong on about half of the 3,200
most frequent forms; pass `--data` (or the Python wheel's bundled data) for
real use. The `g2p` command says so on stderr when it finds no `ru_accents.lex`.

## Cost and switches

The student runs only on sentences that contain a homograph. Over ordinary text (Tatoeba) Russian costs about 1 ms per sentence on
one core with the int8 kernel. `POLYG2P_RU_CTX=0` is the fast option, at the price of the homographs.

- An int8 copy of `ru-ctx.g2p` (15 MB) is compiled into the
  crate, so Russian works with no data folder.
- A `ru-ctx.g2p` in the data folder overrides the built-in copy.
- `POLYG2P_RU_CTX=0` turns the student off. Homographs then take the
  dictionary's first candidate; все/всё keeps the dictionary spelling (no neighbour-word rule).

On aarch64 CPUs with the dot-product extension, Apple Silicon included, the
int8 weights run an inline-assembly `sdot` kernel. It is 3× faster than the
f32 math and changes 5 of 20,000 Tatoeba sentences. `POLYG2P_INT8=0` forces
f32.

Building with `RUSTFLAGS="--cfg polyg2p_portable"` removes both the int8 kernel
and the NEON f32 tiles, so arm64 output matches x86_64 bit for bit (see
[Speed](../README.md#speed) in the README).

## Data

The stress dictionaries (`ru_*.lex`) are built from RUAccent's dictionaries,
MIT since July 2026:

```console
uv run tools/ru_build_lex.py /path/to/Russian-G2P/ru_lexicon data-out
```

Without them, stress falls back to suffix rules and is often wrong. The
Python wheel bundles them.

## Prepositions are proclitics

`на столе`, `под окном`, `в парк`, `с другом`: a preposition directly before a word loses its stress, its vowel reduces
like a pretonic vowel and its last consonant takes the voicing of the next sound (`nə stɐlʲˈe`, `pəd ɐknˈom`, `f park`,
`z drˈuɡəm`); `то` after a hyphen (`кто-то`) is unstressed. A conjunction or particle after the preposition (`за и против`)
is not a stress host, so the preposition keeps its full form; stranded prepositions (before punctuation) are unchanged.
`через` and `перед` keep their weak stress and only assimilate. After a hyphen, `-то`, `-либо`, `-таки` and `-ка` are
unstressed (`что-то`, `кто-либо`, `всё-таки`, `скажи-ка`), and `кое-` keeps a weak stress like `через` (`кое-что` `kˈojɪ ʂto`). Fixed stressed-preposition phrases (`на́ уши`, `за́ город`)
are not listed: they vary in modern speech.

Consequence for `tools/ru_parity.py`: the sentence-level comparison with the Python original now differs on exactly these
words (checked on the first 12 mismatches and 2,500 sentences: every difference is a preposition or `-то`); the
word-level parity is unchanged (845/845 gold words, 555,229/555,229 Wiktionary words exact).

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `с 5 до 10` с пяти до десяти, `2 книги` две книги, `в XXI веке`, `5-летний`, `до 50 км/ч` до пятидесяти километров в час, `1,5 млн` миллиона. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read.

Benchmark: Tatoeba sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 3 824 | 73.1 % | **97.4 %** | 25.8 % |
| spelled-out numerals | test | 959 | 72.6 % | **96.9 %** | 28.5 % |
