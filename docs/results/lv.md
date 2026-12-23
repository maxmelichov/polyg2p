# Latvian (`lv`)

Rules only (`src/lv.rs`, no lexicon, no model). Stress on the first syllable (fixed); the
pitch accent (tone) is not marked.

## Accuracy vs Wiktionary (WikiPron `lav_latn_narrow.tsv`)

Through `tools/collapse_lv.py`. The gold is narrow and carries tone marks on the vowels, so the
collapse drops tone and all length, and merges `e ɛ æ`, `o ɔ uo` and `a ɑ`.

| set | word acc | PER |
|---|---|---|
| held-out 10% of the gold words (md5 of the word, 163 words, never used for a rule) | 92.0% | 1.82% |
| the other 90% (1 494 words) | 94.4% | 1.10% |
| all 1 657 gold words, uniform | 94.2% | 1.2% |
| espeak-ng on the same list | 73.9% | 4.9% |

The gold list has no lemma column; the split is by word. Stress is fixed and unmarked in the gold:
100% by construction. The Wikipedia page for Latvian phonology has no sample passage, so the
passage check was not run.

Open vs closed `e/ē` (`æ` vs `ɛ`): the module uses a stand-in rule (open before a back vowel in
the next syllable, closed otherwise; the quality is lexical in Latvian). Against the gold
words with exactly one `e`: 82% on 587 words, 77% on the 48 held-out ones. This is below the 92%
the plan wanted reported as a target; it is not part of the G1 PER because the collapse merges the two.
Native `o` is written `uo`, loan-shaped words keep `o` (a loan letter, a vowel hiatus, an international prefix or ending, a `-ēt` verb, `-isks` adjective or `-ika` noun outside the native prefix `no-`); this choice is not scored either.

`j` between a consonant and a consonant or the end of the word is the consonant's palatalization
(`rupjš` `rupʲʃ`, `skumjš` `skumʲʃ`), as in all six such gold words (2026-12-15: all gold words
94.2% -> 94.5%, PER 1.17% -> 1.11%).

Not done: tone, lexicon for `e`/`o` quality, secondary stress.

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `2 sievietes` divas sievietes, `5. maijā` piektajā maijā, `2020. gadā` divi tūkstoši divdesmitajā gadā. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read.

Benchmark: Tatoeba and Common Voice sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 370 | 51.4 % | **86.8 %** | 48.6 % |
| spelled-out numerals | test | 92 | 47.8 % | **82.6 %** | 45.6 % |

## 2026-12-23

* More loan stems with `o`: *kom-, sport-, metod-, modern-, mobil-, oper-, anatom-, eiro-, kilo-, termo-* and the endings *-metrs, -tīvs* (*Eiropa* `ɛiropa`, *komentārs*,
  *termometrs*). Wikipedia "Latvian phonology": /ɔ/ is found only in loans; WikiPron has `ɔ` in *Eiropa, komats, moderns, sportisks, termometrs*. In the 175 WikiPron words with
  one *o* (sha256 % 5 != 0) the vowel is right in 147, before in 138.
* *ck* of names is `k` (*Blacks*), but *Trockis* keeps `tsk`.
* *u. c.* un citi, *u. tml., utml.* un tamlīdzīgi (tezaurs.lv); *NSA-na* spells the acronym.
* *Roma* has `uo` in Wiktionary.

## More readings (2026-12-23)

- `krona`, `simbols` have o, not uo (Wiktionary krōːna, simbɔls).

## o in loans (2026-12-23)

* The length is written now (`oː`): before one consonant and a case ending (*autors, dialogs, telefons*), before *-ija* (*harmonija*), *-isks -ika* (*erotika*).
* WikiPron words with one *o* (sha256 % 5 != 0, 174): `uo` against `o` right in 149, with the length in 144. The table above folds both.
* Open: loans without a mark of their own (*kino, joga, romāns, tomāts, despots, pols*) are read with `uo`; an openly licensed list of them would settle it.

## Numerals of rulers and centuries

`Pēteris I` is pirmais, `Pētera I` pirmā, `II Pasaules karš` otrais, `2. pasaules kara` otrā (`src/rulers.rs`). Source: https://lv.wikipedia.org/wiki/Pēteris_I
("Pēteris Pirmais"), "Otrais pasaules karš".
