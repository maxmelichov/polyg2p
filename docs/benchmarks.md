# Benchmarks

Everything here compares polyg2p with espeak-ng 1.52, called through
`phonemizer`, against Wiktionary pronunciations from
[WikiPron](https://github.com/CUNY-CL/wikipron). The scripts are in `tools/`.
Each section says when it was measured; the machine is an Apple M5 laptop with 10 cores.

## How words are scored

Both systems' output and the gold transcription are collapsed to a shared
broad phone set before comparing. Only real pronunciation differences count,
not notation such as `ɾ` versus `t` or a tie bar. The collapse rules for each
language are in `tools/collapse_<lang>.py` and `tools/eval_acc.py`.

```console
uv run tools/eval_acc.py de --data data-out            # 20k most frequent words, frequency-weighted
uv run tools/eval_acc.py de --data data-out --all      # every gold word, uniform weights
uv run tools/eval_acc.py de --data data-out --show 40  # list the misses
```

## Word scores

The table is in the [README](../README.md#word-accuracy): the 20,000 most frequent words in WikiPron, weighted by corpus
frequency, and every word with the same weight, for all built-in languages with a comparable reference. It was measured on 2026-12-22 with the data in the
wheel. The languages read by rule files are in [languages.md](languages.md).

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

Earlier versions of this page gave espeak-ng about 10k sentences per second and polyg2p 35 to 65 times that. Those numbers compared all
cores with one, and espeak-ng measured faster when it was run again; they are replaced by the table above.

An unknown English word costs about 0.5 ms in the default model and 1.6 ms in the large one. Finished words are remembered per thread.

Peak memory of the CLI on 5,000 sentences: English 18 MB, German 14 MB, Persian 33 MB, Arabic 38 MB, Russian with its dictionaries and
context model 82 MB. The lexicons are memory-mapped, so several processes share them.

## Notation agreement with espeak

On 30k random words, the share of words where polyg2p writes exactly what
espeak writes: Spanish 98.6%, Italian 78%, English 45%, German 42%. The rest
are mostly words where espeak is wrong, as the tables above show, or
secondary-stress placement.
