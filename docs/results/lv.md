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

### Loans known from other languages

*kino, romāns, tomāts, despots* have no mark of their own, but many languages share them. `data/lv_intl.txt` has 5,137 stems with an *o* that stand in
at least three of eleven groups of languages (`tools/lv_intl.py`; Wikidata lexemes CC0, Common Voice sentences CC0, CMUdict); a Latvian word whose stem,
without ending and suffix, is in the list keeps its `o`. That such a word is a loan with a plain `o` is a guess, not a reading from a dictionary; no word is
taken out of the list by hand. What limits it are classes:

* A stem of one syllable is not used: *koks, skola, tornis* are shared as widely as *bloks, tosts*, but are old in Latvian and have `uo`.
* The *o* of a native suffix (*matots, degošs, mironis, -ojums, -ošana, -otājs*) asks for five groups; the diminutive *-iņ-*, *-oņ-* and the participle *-īt-*
  are taken off first; gerunds in *-ot*, *no-* with no other *o*, *šo-* before a time (*šorīt*) and the conjunction *tomēr* are native.
* New endings and first parts: *-itāte, -ācija, -oze*; *kino-, neiro-, person-* (25 first parts, a list by hand). Agent nouns in *-ējs*, nouns in *-one* and *-nieciska* are native (`uo`).

Known to be wrong still: loans of one syllable (*bloks, joga, zona*), loans in *no-* (*novele, notārs*), the verb form *melo* (read like *kino*), old loans of two
syllables that have `uo` (*balkons, patrona, matrozis*), *tetovējums* and other nouns in *-ējums* from loan verbs.

Development figures of 2026-12-23, `uo` against `o` in words with one *o*, verbs left out. The gold is the *Mūsdienu latviešu valodas vārdnīca* (CLARIN-LV
20.500.12574/163, CC BY-SA 4.0: scoring only), which writes `uo` or a long `õ` for a part of its words. They belong to an earlier version, which also had about
50 exceptions picked from the errors of these very words; those are gone, and **the figures of the version described here are still to be measured** (they will
be lower). The third that was not looked at (sha256 of `m` + word, % 3 = 0) was scored with every version too, so it is no test.

| words | n | before | earlier version |
|---|---|---|---|
| `uo`, looked at | 2243 | 93.2% | 97.4% |
| `uo`, not looked at | 1170 | 92.6% | 95.1% |
| `o`, looked at | 355 | 70.7% | 83.4% |
| `o`, not looked at | 158 | 66.5% | 77.8% |
| WikiPron, one *o*, looked at | 116 | 86.2% | 89.7% |
| WikiPron, one *o*, not looked at | 59 | 84.7% | 91.5% |

Tēzaurs, the MLVV and the LLVV are CC BY-SA 4.0 and the phonetic corpus fonLATE is for academic use (CLARIN ACA), so none of them can be used for a list. The
Database of Latvian Morphemes (DLMDM, CC BY 4.0) marks roots as borrowed, but covers few letters of the alphabet yet: 49 borrowed roots with an *o*.

## Numerals of rulers and centuries

`Pēteris I` is pirmais, `Pētera I` pirmā, `II Pasaules karš` otrais, `2. pasaules kara` otrā (`src/rulers.rs`). Source: https://lv.wikipedia.org/wiki/Pēteris_I
("Pēteris Pirmais"), "Otrais pasaules karš".

## 2026-12-25: frequent words

- Stress on the second syllable of `labdien`, `paldies`, `aizvien`, *vis- jeb- ne-* adverbs and pronouns; open e `æ` before a back vowel and by the e of the next syllable (`cilvēks`, `dzeltens`); *-žs -čs -cs* are one sibilant.

## 2027-01-01: words, short forms and loans

- Closed and open *e* (*vēlēšana*, *spēlētājs*; closed before š ž č), *o* of *basketbols*.
- English words that the language uses (`data/english_in.tsv`, `src/english_in.rs`) are read with English sounds mapped to its own; words the language has itself are left out (`tools/english_in/native.txt`).

WikiPron, development words (1,311; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 93.1% | 90.6% |
| now | 93.1% | 90.6% |
