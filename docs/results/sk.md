# Slovak (`sk`)

Rules only (`src/sk.rs`, no lexicon, no model). Notation follows `cs.rs`
(`h`, `x`, `ts tʃ`, `aʊ eʊ oʊ`, `r̩ l̩`); stress is fixed on the first syllable.

## Accuracy vs Wiktionary (WikiPron `slk_latn_broad.tsv`)

`tools/eval_acc.py sk` and the split below, both through `tools/collapse_sk.py`
(strips o/ɔ, e/ɛ, ɦ/h, ɫ/l, v/w/ʋ, glide-vs-hiatus spelling of `ia ie iu`, consonant
length; keeps vowel length, the palatal series and the voicing).

| set | word acc | PER |
|---|---|---|
| held-out 10% of the gold words (md5 of the word, 1 520 words, never used to write a rule or a stem) | 91.9% | 1.31% |
| the other 90% (14 374 words; the loan-stem list below was mined from these) | 92.3% | 1.36% |
| top 20k frequent words in the gold, frequency-weighted (6 008 words) | 94.0% | 1.2% |
| espeak-ng on the same frequent list | 70.4% | 7.8% |

The gold list has no lemma column, so the held-out split is by word, not by lemma.
Stress is fixed (first syllable) and the gold has no stress marks, so stress accuracy
is 100% by construction. Published sample sentence (Wikipedia, "Slovak phonology"):
PER 6.8% after collapsing; the differences are `ʎ` for the published `l` in `hádali`, `x`
for `ɣ` before the next word's voiced `j`, `ʃ` for `ʂ`.

## What the module does

- palatals `ď ť ň ľ`; `d t n l` palatalised before `i í e` in native words, hard before
  `é`, in the hard adjective endings `-ej -eho -emu` (`každej`, `krásneho`), and in the whole of a word
  that carries a loan morpheme (`-ita -ent -ista -izmus -atív -ický -álny tele- inter-`, `-ika` after a
  short syllable, `-Xia` after a long vowel, ...) or a letter native words lack (`f g x ó`); the
  negative prefix `ne-` stays soft (`neinteligentný`). Loans with no such mark (`tenis`, `moderný`) remain errors;
- `ia ie iu` rising diphthongs, hiatus in loan endings (`-cia -zia -gia -ium`, and `-ria -nia`
  after an accented vowel); `ô` = `u̯o`, `ä` = `æ`, `au eu ou` diphthongs;
- syllabic `r l` (`vlk`, `krv`) and long `ŕ ĺ`; `ch` = `x`; `dz dž`;
- voicing assimilation and final devoicing; `v` is `f` word-initially before a voiceless
  obstruent (`vták`) and word-finally after a consonant (`krv`); after a vowel, at word end or before an
  obstruent or a nasal, it is the coda glide of the codified pronunciation (`rokov` `rokoʊ`, `pravda`,
  `slávny` `slaːu̯ni`, `dievča` `ɟɪ̯eʊtʃa`; written `aʊ eʊ oʊ` after a short a e o, as spelled `au eu ou`),
  but not when that vowel ends a preposition or a prefix: there `v` opens the word or the stem and is `f` as at
  the start of a word (`pre všetky` `prefʃetki`, `avšak` `afʃak`, `návšteva`, `predovšetkým`, `povstanie`);
- `-cia` loans (`polícia`, `lekcia`, `generácia`, `existencia`; 112 of 112 hard in the gold) and the native
  `ten tento tej tejto teda vtedy jeden jedenásť` keep `d t n l` hard, also after a preposition (`v tejto`);
- a one-syllable preposition and its word form one stress unit; a few clitics are unstressed.

Not done: loan words with no loan morpheme or letter, the rhythmic law, secondary stress.

2026-12-15 (v after a vowel except after a preposition or a prefix, `-cia`, demonstratives): all 15 894 gold words
92.3% -> 94.0% exact, PER 1.44% -> 1.18% (scored in-sample: the counts above come from the same list).

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `2 ženy` dve ženy, `pred 3 rokmi` pred troma rokmi, `5. mája` piateho mája. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read. The gender comes from an ending table (`data/num_gender.tsv`).
Before a feminine noun in the accusative 1 is `za jednu minútu`, by the words of `data/one_forms.tsv` and the nouns that the CLDR counts. The same table has the forms after `v` and `na` (`v jednom dome`).

1 before the genitive in -a of a masculine noun, which is the accusative of a living being, is `videl som jedného študenta` (`data/counted_case.tsv`, from Tatoeba).

Benchmark: Tatoeba and Common Voice sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once. The ending table was learned without the test sentences.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 663 | 64.9 % | **88.7 %** | 39.7 % |
| spelled-out numerals | test | 177 | 70.1 % | **89.8 %** | 37.9 % |

## Changes of 2026-12-23

- An `f` voiced before an obstruent is `v`, not the glide of a written v: `Afganistan` ˈavɡanistan (Wiktionary avɡaɲistan).
- `70-tych`, `1970-tych rokov` are `sedemdesiatych`; `Jozef II.` is an ordinal. `20-ročný`, `11ročná` are one word, `5minút` two.

## 2026-12-23: faults of the text pass

The letter of `od D1` keeps its name; ŽSR, ČSR are said by letter names; 1 000 000 is jeden milión in two words.

## 2026-12-25: frequent words

- More loan stems keep a hard d t n l before e i (`hotel`, `termín`, `test`, `model`, `partner`), and so do `teraz`, `tie`, `žiaden`, prefixes in *od- pred-* before i (`odísť`), feminine endings in *-ej* (`peknej`) and persons' plurals in *-ní*; `videl`, `ďalej`, `umožní` stay soft.

## 2026-12-26: English names and loans

- `data/english_loans.txt` (563 words written by hand: names, computers, music, food, sport) keep their English sounds, with the endings of the language: `Jack` ʤˈek, `trailer` trˈejler with a hard l. A word that is also a word of the
  language is left out.

## 2027-01-01: words, short forms and loans

- *exil* with gz, *s* said z, more hard loans. The reading of *ö* as e and *ü* as i rests on three development words only.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (12,671; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 92.5% | 94.3% |
| now | 93.1% | 94.3% |
