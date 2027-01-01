# Belarusian (`be`)

Rules (`src/be.rs`) and a compiled-in stress model, Cyrillic script (narkamaŭka). Soft consonants before е ё ю я і ь, hard `ж ч ш ц р`,
`дз`/`дж` affricates, *dzekanne*/*cekanne* (`дзень` dzʲɛnʲ), `г` `ɣ` (soft before a soft vowel), `ґ` `ɡ`, `ў`
`w`, iotation, regressive voicing assimilation (в does not trigger it) and final devoicing, з/с taking
the place of a following ж ш ч дж, softness assimilation before a soft л н с з ц, geminates (`жыццё`).
Notation is the broad Wiktionary one (`a ɛ i ɨ`, `ɣ x ɫ`, `ʐ ʂ`), not espeak's: espeak's `be` voice
ships without its dictionary and writes `ɑ` and a retroflex `ɭ`.

## Stress and akanne (2026-12-22)

Belarusian spelling writes *akanne* and *jakanne* (вада́ / во́ды, зямля́ / зе́млі), so an unstressed о е э that is still written
keeps its vowel; earlier versions reduced it again. What the spelling leaves out is the stress. It comes from, in order: an explicit
mark (U+0301), `ё`, a single written `о` in a word of up to three vowels, 193 hand-written frequent words (`STRESS_TABLE`), and a
character n-gram classifier with an exception list (`data/be_stress.bin`, 2.2 MB, compiled in), converted from the Belarusian
accentor of silero-stress (MIT, see `NOTICE`) by `tools/stress_ngram_export.py`. Its authors do not say what it was trained on, so the sets below may overlap its training data; the split only
keeps the hand-written table apart.

New reading rules: infinitive or finite form of вучыць / вучыцца and similar pairs after a governing verb, рукі / бацькі / музыкі by
context; prepositions voice, soften and assimilate with the next word (`з татам` s tˈatam); не, без -> `nʲa`, `bʲas` before a first
stressed syllable; і -> `ɨ` after a hard consonant; -сцк- -> `sk`; hushers before ц and in -шся; `ґ` in the listed roots.

`tools/stress_eval.py` counts words of two or more vowels whose stressed vowel is right. Every set was cut by sha256 of the item
(one fifth = test) before it was read; the sets are CC BY-SA or LGPL and used for evaluation only.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| running text (Malinauka, alex73/benchmarks-stress-bel) | dev | 17 167 | 2.3 % | **96.9 %** | 47.7 % |
| running text (Malinauka, alex73/benchmarks-stress-bel) | test | 4 207 | 2.5 % | **96.3 %** | 48.1 % |
| homograph sentences (Common Voice part of the same) | dev | 2 275 | 0.0 % | **90.9 %** | 46.8 % |
| homograph sentences (Common Voice part of the same) | test | 589 | 0.0 % | **88.0 %** | 48.9 % |
| BelG2P transcriptions, stress of the unmarked word | dev | 8 026 | 1.7 % | **98.1 %** | 33.0 % |
| BelG2P transcriptions, stress of the unmarked word | test | 2 115 | 2.5 % | **98.0 %** | 33.6 % |
| BelG2P transcriptions, segments | dev | 8 159 | 88.7 % | **91.7 %** | - |
| BelG2P transcriptions, segments | test | 2 151 | 88.3 % | **91.2 %** | - |
| GrammarDB forms | dev | 80 673 | - | **99.6 %** | - |
| GrammarDB forms | test | 21 007 | - | **98.2 %** | - |

Weighted by how often the forms occur in Common Voice text, GrammarDB forms are right on 99.5 % of the dev tokens but only 92.4 % of the test
tokens: the hand-written table of frequent words was corrected while looking at dev, so the lower number is the one to trust.

Before this change words outside a small table got no stress mark; "before" is the share that table covered.

## Accuracy vs Wiktionary (WikiPron `bel_cyrl_narrow.tsv`)

`tools/eval_acc.py be --words` with `tools/collapse_be.py` (folds dental/palatal marks, ɫ/l, ɣ/ɦ, hushers,
the affricate series, ɑ/a, ɛ/e, geminates). The gold covers Belarusian words, names and loans with
inconsistent reduction (many entries are written unreduced), so it does not test akanne.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (594, frequency-weighted) | 99.7% | 0.3% | 99.7% | 0.5% |
| all lower-case Cyrillic gold headwords (6 618, uniform) | **93.3%** | 1.0% | 91.9% | 1.2% |

2026-12-22: softness now goes leftwards through a whole cluster (ачарсцвелы, канцлер) and лл, ддз before a soft vowel are one long soft consonant
(вяселле, суддзя), as in BelG2P. The fold no longer counts the softness of д т before a soft н, where the two references contradict each
other (дні: d in WikiPron, dʲ in BelG2P); this raises both systems.

| set, new fold | before | now | espeak |
|---|---|---|---|
| 594 frequent words, Russian weights | 99.9% | **99.9%** | 99.7% |
| 2 748 words of the Belarusian Tatoeba sentences, weighted by count | 96.1% | **96.2%** | 94.9% |
| all 7 229 headwords, uniform | 94.4% | **94.6%** | 91.7% |
| BelG2P transcriptions, segments, dev (8 158) | 96.6% | **97.1%** | - |

Most of what is left in the frequent words is initial і, which WikiPron writes `ji` in 130 of 131 words, stressed or not; the module writes the j only
under stress.

Treat the numbers as "reading as spelled, with the consonant rules right", not as the accuracy of a
spoken Belarusian reading.

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `2 хвіліны` дзве хвіліны, `каля 10 метраў` каля дзесяці метраў, `5 мая` пятага мая, `3-га` трэцяга. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read. The gender comes from an ending table (`data/num_gender.tsv`).
Before a feminine noun in the accusative 1 is `праз адну хвіліну`, by the words of `data/one_forms.tsv` and the nouns that the CLDR counts.

A thousand is accusative after a preposition with that case or a verb form that stands before an accusative (`купіў адну тысячу кніг`, `праз адну тысячу
гадоў`; `data/counted_case.tsv`), and 1 and 21 before a genitive in -а are аднаго. Sentences in which a writer spelled тысяча out, given with `1000`:
30 of 38 in Common Voice files not read while the rules were written get the writer's form, 4 before.

Benchmark: Tatoeba and Common Voice sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once. The ending table was learned without the test sentences.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 4 000 | 70.3 % | **91.5 %** | 60.4 % |
| spelled-out numerals | test | 1 000 | 71.3 % | **89.7 %** | 60.3 % |

## Acronyms and Roman numerals (2026-12-23)

An acronym with no vowel is spelled (`СССР`, `НПК`); `ЗША` stays a word (Wiktionary ʂːa). `Людовік XVI` is an ordinal. `і г.д` is read without its last period too.

## 2026-12-23: faults of the text pass

Acronyms of two consonants and a vowel are said by letter names (БДУ бэ-дэ-у, be.wikipedia "Абрэвіятура"); ЗША stays a word, as Wiktionary has it.

## Short forms before a name (2026-12-24)

г. в. с. р. п. вул. вобл. before a name with a capital are горад, вёска, сяло, рака, пасёлак, вуліца, вобласць, in the case that the preposition or the noun before
them asks for (у горадзе Мінск, герб горада Мінска), else in the nominative. п. is пасёлак by a count: 3 of 3 in 850 articles of be.wikipedia. `г. п.` and `р. п.` are still letter names.

## 2026-12-25: frequent words

- The Russian letters и щ ъ are read in a Russian word.

## 2027-01-01: words, short forms and loans

- Stress of 30 common words and of the tens.
