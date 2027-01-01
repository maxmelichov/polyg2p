# Ukrainian (`uk`)

> **Note, 2027-01-01.** The scores on this page from before this date were made with
> stress tables (`data/uk_suffix.tsv`, `data/uk_stem.tsv`) counted on all words, the test words included, so
> they can be too high and none of them is a held-out score. The program still ships
> with tables that know every word; scores on test words now come from a build without them (`tools/held_out_build.py`); see
> [data-files.md](../data-files.md#what-ships-and-what-is-scored).

Rules-only engine with ending/stem stress statistics compiled in, plus an optional
CC BY-SA stress lexicon (`uk.lex`). Output follows espeak-ng's `uk` symbol
conventions; the pronunciations follow standard Ukrainian orthoepy where espeak
is wrong (palatalization, no final/pre-voiceless devoicing, в never `f`).

## Evaluation

Gold: WikiPron `ukr_cyrl_narrow.tsv` (53k entries), collapsed with
`tools/collapse_uk.py`. Word list: the 20 000 most frequent wordfreq words that
have a gold entry, frequency-weighted (the `eval_acc.py` default).

The gold file has no stress marks, but it encodes stress through unstressed-vowel
reduction (а→ɐ, е/и→e, у→ʊ). `eval_acc.py` strips `ˈ` *before* the per-language
collapse runs, so in that harness only segments are scored. `tools/uk_eval.py`
runs the same evaluation with a stress-aware collapse (our/espeak stress marks
are turned into the gold's vowel reduction, so a wrong stress is an error).

| configuration | eval_acc (segments only) | uk_eval (segments + stress) |
|---|---|---|
| espeak-ng `uk` | 79.7 % word acc, PER 6.1 % | 69.1 % word acc, PER 12.4 % |
| polyg2p rules only | **99.4 %**, PER 0.1 % | **97.9 %**, PER 1.4 % |
| polyg2p + `uk.lex` (`POLYG2P_DATA`) | 99.4 %, PER 0.1 % | **98.8 %**, PER 0.5 % |
| rules only, statistics built without the 20k eval words | 99.3 %, PER 0.1 % | 95.0 %, PER 3.0 % |

The last row is the honest generalization figure for the compiled-in tables: the
ending/stem statistics in `data/uk_*.tsv` are derived from the whole gold file
(as `it_suffix.tsv` is for Italian), so the 97.9 % row partly reflects endings
and stems the tables have seen. Unweighted, on polysyllabic eval words with
recoverable stress, the statistics alone place the stress correctly in 80.0 % of
held-out words (ending table alone 76.7 %; espeak 56.5 %, which mostly defaults
to the penult).

Speed: 20k words in 0.06 s user time (the CLI, release build).

## Stress against an independent dictionary (2026-11-28)

The two tables above are scored on WikiPron, which gives stress only through vowel reduction. A stress-only dictionary
(lang-uk, 2.78 M word forms; evaluation only, nothing from it is in the repo) scores the stress position of 5,000 sampled
forms (frequent head, mid, rare tail; dev and test halves cut by md5 parity, test scored once). Before this change the
rules-only engine put the stress right on 84.2 % of the test half (espeak-ng 59.3 %) and the engine with the Wiktionary pack on
93.0 %. Three changes, all from Wiktionary's accented paradigms (en.wiktionary via kaikki.org, 357k forms):

- `data/uk_stem.tsv`, `data/uk_suffix.tsv` are rebuilt from every accented inflected form instead of WikiPron's 53k headwords
  (`python tools/uk_stress.py --kaikki kaikki_lex.tsv`; still aggregate counts only): rules-only dev 84.0 -> 90.8 %.
- `data/uk_stress_exceptions.tsv` (`tools/uk_exceptions.py`; replaced on 2026-12-23, see below): the frequent forms of a Ukrainian text pool (top 5,000) for which
  Wiktionary gives exactly one stressed vowel and the statistics another (394 rows: ії, хіба, село, душа, кажу, коня ...).
  Forms with two Wiktionary readings are not listed.
- 11 rows of the hand-written table contradicted Wiktionary (нього, одного, інші, відповіді, завдяки ...) and were corrected.

| stress position, test half (n = 2,457) | before | after | paired 95 % CI of the gain |
|---|---|---|---|
| rules only | 84.2 % (CI 82.7-85.6) | **91.9 %** (90.8-92.9) | +6.3 .. +9.0 |
| with `uk.lex` | 93.0 % (92.0-94.0) | **94.6 %** (93.7-95.5) | +0.8 .. +2.4 |

Segments are unchanged: on 7,543 words the old and new output differ only in the position of the stress mark.
`його` is still stressed on the last vowel: Wiktionary lists його́ first and йо́го second, the stress dictionary has only
йо́го; that is a convention between sources, not an error we can settle from either. Two-reading forms need a context model
(the `uk-ctx.g2p` encoder), not a table.

## Stress in running text (2026-12-22)

Benchmark: the [Ukrainian lexical stress benchmark](https://github.com/lang-uk/ukrainian-tts-preprocessing) (Apache-2.0, 1,026
hand-marked sentences; evaluation only), cut by sha256 of the sentence into dev (four fifths) and test before it was read; stressed
vowel right on words of two or more vowels (`tools/stress_eval.py`), n = 5,980 in dev:

| dev, 2026-12-22 | stress right |
|---|---|
| espeak-ng | 57.3 % |
| before this pass | 86.9 % |
| with the lexicon of ukrainian-word-stress, **withdrawn** | 93.6 % |
| without it | 87.3 % |
| **now**: plus `data/uk_hrinchenko.tsv` and `data/uk_stress_hand.tsv` (2026-12-24) | **90.0 %** |

An earlier state of this work used a stress lexicon made from the dictionary of
[ukrainian-word-stress](https://github.com/lang-uk/ukrainian-word-stress) (2.78 M forms) and a context model trained with it. The
dictionary behind it states no licence, so neither is part of the package or of the repository. The test part was scored
once, with that lexicon: 94.3 % (n = 1,307; 88.6 % before, espeak-ng 59.5 %). **That test number belongs to the withdrawn
version**; the present one has dev numbers only, and they are slightly flattering, because errors on dev were looked at while the
hand-written rows were chosen. `data/uk_hrinchenko.tsv` has test words too (1,438 of 7,398 rows); the build of
`tools/held_out_build.py` leaves them out (docs/test-hygiene.md).

What stands in its place:
- `data/uk_hrinchenko.tsv`, 6,387 forms: the accents printed in Borys Hrinchenko's Словарь української мови (Kyiv 1907-1909),
  which is in the public domain, from the proofread pages of
  [Ukrainian Wikisource](https://uk.wikisource.org/wiki/Словарь_української_мови_(1924)). `tools/uk_hrinchenko.py` inflects the
  headwords with the printed endings and keeps the forms that occur in Tatoeba and Common Voice sentences and that the
  statistics stress otherwise. Words whose stress has changed since (держа́ва, океа́н, отри́мати ...) are left out by a hand-written list.
- `data/uk_stress_hand.tsv`: corrections of frequent forms, written by hand after reading the most frequent words of the same
  sentences with the stress the tables gave them (жінки́, руці́, сім'я́, бе́резі).
- мене, тебе, себе, того, цього ... move their stress to the stem after a preposition (до ме́не).

Looked at and not used, because their marks come from the same dictionary or their origin is not stated: the Voice of America
text of lang-uk/ukrainian-tts-preprocessing (marked by a recogniser that was trained on text stressed with that dictionary),
accentuk, Yehor/uk-stresses, the Ukrainian accentor of silero-stress. The stress marks of Wikidata's Ukrainian lexemes (CC0) name no
source.

To use the dictionary anyway, build `uk_accents.lex` with `tools/uk_build_lex.py` (and `uk_ctx.bin` with
`tools/uk_ctx_train.py`) and put it in the data directory; check its licence for your use first. Dev is then 93.9 % (93.4 % without
the context model).

## Where the stress data comes from (2026-12-23)

The rule of the package is: no share-alike data. Four Ukrainian tables were computed from Wiktionary (CC BY-SA). What each was
worth, on the dev sentences above (n = 5,977), on 2,543 dev forms of the stress dictionary (evaluation only) and in 100,000 words of
Tatoeba:

| tables | sentences | dictionary forms | words of running text that change |
|---|---|---|---|
| all | 89.4 % | 92.8 % | |
| without `uk_stem.tsv` | 85.0 % | 88.1 % | 3.2 % |
| without `uk_suffix.tsv` | 80.8 % | 82.8 % | 4.1 % |
| without `uk_stress_exceptions.tsv` | 87.6 % | 91.7 % | 1.6 % |
| without `uk_homograph_fix.tsv` | 89.4 % | 92.8 % | 0.1 % |
| without all four | 63.3 % | 61.7 % | 14.1 % |
| **now: exceptions and homograph rows replaced** (2026-12-24) | 90.0 % | 93.2 % | 0.6 % |

`uk_stress_exceptions.tsv` (394 rows) and `uk_homograph_fix.tsv` (32) are gone. In their place:
- `data/uk_hrinchenko.tsv` now has the words from мертвець to the end of Н, whose pages Wikisource lacks, from a text copy
  of the 1907-1909 edition, and 54 words accented elsewhere in its text (село́, зако́ну). A row stands where Hrinchenko contradicts the
  statistics, so it can be wrong where the language has moved or where the form belongs to a rarer word (морю́ of мори́ти for мо́рю).
  A reader found 10 of 150 random rows and 22 of the 392 among the 6,000 most frequent words wrong. Left out since: all of these, 83 more
  found by reading, and 270 of 683 rows that were read once each on 2026-12-24 (the other 413 stay). Before those 683 were read, a random
  150 of the rows then unread had 3 wrong, so some 2 % of the 3,800 rows that nobody has read one by one may still give an accent that is
  not today's. Which words have moved (`MODERN` in `tools/uk_hrinchenko.py`) is the judgement of the readers, without a source.
- `data/uk_stress_hand.tsv` has 498 more forms. 417 are written by hand: the most frequent words of the sentences that Hrinchenko does
  not decide were read through, and the wrong ones corrected. 81 follow a rule (надає́, встає́ш; вела́, заросла́; чию́;
  кіломе́три; зако́ном).

Of the 20,000 most frequent words 338 have another stress than with the old tables (abbreviations left out). By the authors' reading some
328 are better and 10 have two readings or two accepted accents (само, боляче, гаю, пляшки). Where two accents are in use the table has one of them: по́душка (also поду́шка), докі́р, доко́ри (also до́кір, до́кори).

`uk_stem.tsv` and `uk_suffix.tsv` are still counts over Wiktionary's forms. Tried in their place, each with a list of
single forms of its own (not yet the final hand-written ones; the present tables gave 89.1 % and 92.8 % in the same simulation):

| statistics from | sentences | dictionary forms |
|---|---|---|
| Hrinchenko, 670,000 inflected forms, more forms by rules of derivation, loans by the Russian accents of RUAccent (MIT) | 82.5 % | 83.1 % |
| the same, all matching starts and endings voting | about 84 % (two thirds of the sentences) | about 86 % (half of the forms) |
| plus Holoskevych, Правописний словник (Kharkiv 1929) | 88.4 % | 91.3 % |

Hrinchenko lacks the vocabulary of the last hundred years, and rules of derivation do not make it up. The 1929 dictionary comes close,
with much larger tables (193,000 rows and a list of 5,500 forms), but its author was rehabilitated posthumously in 1989, and Ukrainian law (No. 2811-IX, Art. 31(6))
counts 70 years from there: it is public domain in the United States and, by life plus 70 years, in the EU, not in Ukraine. It is used since 2027-01-01, see [below](#where-the-stress-comes-from-2027-01-01).

## What is implemented (`src/uk.rs`)

Segments
- Vowels `a o u ɛ ɪ iː` (espeak writes і as `iː` in every position); no vowel
  reduction, as espeak.
- я/ю/є: `j`+vowel word-initially, after a vowel, after the apostrophe and after
  ь; after a consonant they soften it (dentals, р) or give labial/velar + `j`
  (свято `sʲβjˈat̪o`, бюро `bjurˈo`). ї is always `jiː`. і softens dentals.
- Soft consonants: `ʎ ɲ` (espeak's symbols) and `tʲ dʲ sʲ zʲ tsʲ ʣʲ rʲ`.
  Softness spreads leftwards through dental clusters (пісня, кістці, Дніпро,
  світ `sʲβˈiːt̪`).
- в is `β` everywhere; г `h`, ґ `ɡ`, щ `ʃʧ`, дз/дж affricates, т `t̪` (`d̪` when
  voiced by assimilation, as espeak writes it), ц `ts` (fold.rs makes it `ʦ`
  word-finally).
- Regressive voicing before voiced obstruents (боротьба `borodʲbˈa`, вокзал,
  якби, футбол `fud̪bˈol`); no devoicing before voiceless consonants or
  word-finally (ложка `lˈoʒka`, дід `dʲˈiːd`) except г → `x` in легко, вогко,
  нігті, кігті, дьогтю and initial з- before a voiceless obstruent.
- Sibilant clusters: зш/сш/зж/сж/зч/сч (зшити `ʃʃˈɪt̪ɪ`, розчарований
  `roʒʧ…`), шся/жся → `sʲsʲ`/`zʲsʲ`, -ться → `tsʲːa`, тч/дч/тш/дш, тс/дс/дц
  (відсотків `βiːʣsˈotʲkiːβ`), книжці/дошці/річці, стськ → ськ, стн → сн
  (шістнадцять), нтств → нств.
- Doubled letters are written twice, both soft (життя `ʒɪtʲtʲˈa`, знання
  `znaɲɲˈa`), as espeak writes `ˈanna`.
- Hyphenated compounds keep one stress per part (будь-який `bˈudʲjakˈɪj`);
  Latin-script words get a rough Cyrillic reading; abbreviations грн, кг, км,
  млн, млрд, тис, вул, обл are expanded. м. с. р. вул. before a name with a capital are місто, село, річка, вулиця in the case that the
  preposition, an adjective or a noun before them asks for (у місті Київ, жителі міста Києва), else in the nominative; обл. follows its
  adjective; verbs are told from nouns by their endings only, and a verb of going after у is not looked for (`приїхав у м. Київ` is read у місті).
  п. before a name is пан / пані: no example was found to count, so п. as пункт or селище is not covered.

Stress (vowel index from the end), first hit wins:
1. built-in table of function words, pronoun paradigms and numerals (hand-written);
2. `uk_accents.lex` or `uk.lex` if the data directory has one (neither is shipped);
   then the table of common words, `data/uk_stress_hand.tsv` and `data/uk_hrinchenko.tsv`;
3. `data/uk_stem.tsv`: longest word start (4–8 letters) all of whose gold words
   stress the same syllable counted from the start (fixed stem stress);
4. `data/uk_suffix.tsv`: longest ending (1–9 letters) with ≥2 words and ≥60 %
   agreement (stress counted from the end); `-ся/-сь` verbs fall back to the
   base verb's ending;
5. penultimate syllable.

Both tables are pruned to entries that change the prediction of the next shorter
key (2.2k endings, 5.1k stems, 150 KB of TSV). They hold aggregate counts only.
The mark goes directly before the stressed vowel (`ukrajˈiːna`), as espeak's.
Monosyllables are stressed except the proclitics в з й ж б у, and before another word the small words below.

Numbers: `cardinal` gives nominative masculine forms with feminine agreement for
тисяча (одна тисяча, дві тисячі, п'ять тисяч) and the мільйон/мільярд/трильйон
plural forms. Decimal separator "кома". Symbols: % відсотків, $ доларів, € євро,
£ фунтів, ₴ гривень, & і, + плюс, @ собака, ° градусів, = дорівнює. Latin
letter names for acronyms (`LETTERS`).

## Error analysis (stress-aware, rules only)

Of the remaining 2.1 % (frequency-weighted):
- ~70 % are stress: words whose stress neither the built-in table nor the
  statistics predict (mobile-stress nouns in oblique cases, perfective verbs,
  names). The lexicon fixes most of them (98.8 %).
- the gold's extra assimilations we do not write: н before сь+к stays hard in the
  gold (українські `…nsʲki`), and the gold does not soften с before тʲрʲ
  (зустріч `zustʲrʲ…` vs our `zusʲtʲrʲ…`); both are narrow-transcription
  choices rather than errors.
- г → `x` in легко/могти (standard orthoepy, the gold keeps `ɦ`).
- gold oddities: ж transcribed `ʒɛ`, пан with `pˠɑ`, abbreviations (грн),
  a few words with a second stress variant the gold does not list.

Segmental differences from espeak that are deliberate (espeak is wrong): espeak
devoices before voiceless consonants and word-finally (все `fsˈɛ`, вовк `βˈofk`,
ложка `lˈoʃka`), voices before в (свято `zβjˈat̪o`), does not palatalize most
soft consonants (життя `ʒˈɪt̪t̪ja`, кінця `kˈiːntsja`), writes шв/хв as `ɬβ`/`ɣβ`,
and reads numbers wrongly (1000000 → "один тисяча").

## т between н and с (2026-12-23)

`-нтськ-` and `-нтств-` lose the т: студентський st̪udˈɛɲsʲkɪj, агентство (Wiktionary: гігантський, абонентський with nʲsʲk). `-ндськ-` keeps its дз.
`Петра I`, `II світова війна` are ordinals.

## Known gaps

- Stress of out-of-table words with mobile stress (oblique cases, perfective
  verb forms, proper names): the ending/stem statistics reach ~80 %; use the
  lexicon pack for the rest.
- Homographs (сестри́ of the sister / се́стри sisters, за́мок/замо́к) take one reading, the more frequent one; only pronouns after a
  preposition follow the context.
- Secondary stress in compounds is not marked (espeak marks some, e.g. її
  `jˌiːjˈiː`).
- Numbers: case and gender follow the sentence since 2026-12-22 (`src/slavic_num.rs`, last section).
- Semi-palatalization of labials/velars before і is not written (espeak does
  not write it either).

## Files

- `src/uk.rs` — the engine, unit tests (56 words).
- `data/uk_suffix.tsv`, `data/uk_stem.tsv` — aggregate stress statistics
  (`tools/uk_stress.py`), counted over Wiktionary's forms (CC BY-SA; see NOTICE).
- `data/uk_hrinchenko.tsv` (`tools/uk_hrinchenko.py`), `data/uk_stress_hand.tsv` — accents of single forms.
- `tools/uk_stress.py` — derives `uk_lex.tsv` (for the CC BY-SA pack:
  `build_lex uk_lex.tsv uk.lex`) and the two tables; `--eval WORDS` holds words
  out and reports the statistics' accuracy.
- `tools/collapse_uk.py` — collapse for `eval_acc.py`; `tools/uk_eval.py` — the
  stress-aware run.

The lexicon is read from `$POLYG2P_DATA/uk.lex` inside the module (a `OnceLock`
in `uk.rs`); `G2p::new(data_dir)` / `g2p --data` do not reach it until `lib.rs`
gains a `uk` resource slot like `it.lex`.

## Numbers in running text (2026-12-22)

`src/slavic_num.rs` gives a number the case and gender of its sentence: `2 книжки` дві книжки, `5 травня` п'ятого травня, `у 2020 році` ... двадцятому році, `о 5 годині` о п'ятій годині. Preposition, noun ending, month, year
and century words decide; units, thousands and millions are written out before the number is read. The gender comes from an ending table (`data/num_gender.tsv`).
Before a feminine noun in the accusative 1 is `через одну хвилину`, by the words of `data/one_forms.tsv` and the nouns that the CLDR counts.

Benchmark: Tatoeba sentences with spelled-out numerals, the numerals rewritten as digits; right = the digits are read exactly as
the writer spelled them (for espeak-ng: as espeak-ng reads the spelled-out sentence). Cut by sha256 of the sentence before
scoring; test was scored once. The ending table was learned without the test sentences.

The Ukrainian rows of that table were first learned with the word list of ukrainian-word-stress and are now learned from Tatoeba (CC BY
2.0 FR) and Common Voice (CC0) sentences alone: dev 95.9 % (2026-12-22). The 96.0 % and the test number 94.8 % in the table belong to the
first version; test was not scored again.

| set | part | n | before | after | espeak-ng |
|---|---|---|---|---|---|
| spelled-out numerals | dev | 2 398 | 73.3 % | **96.0 %** | 22.3 % |
| spelled-out numerals | test | 619 | 74.5 % | **94.8 %** | 21.8 % |

## 2026-12-23: faults of the text pass

After 2, 3, 4 a noun in -и -а -я has the stress of its genitive singular (два ро́ки, дві жі́нки, два вікна́), but only when the tables have its singular: most words in -и that they do not know are imperatives, infinitives, adverbs and adjectives, and these keep their own stress (два нові́ буди́нки, два завжди́ ра́зом). Nouns in -і keep the stress of their plural, right or wrong. The particles and prepositions б ж й в з at the end of a sentence are words (`Я хотіла б.`), not letter names; `пункт б.` is not told from them; ЗСУ США СБУ КМУ are said by letter names.

## Small words (2026-12-25)

Prepositions, conjunctions and particles (`і на до не що як` …, `WEAK` in `src/uk.rs`) have no stress before another word of the phrase. Alone they keep it.
espeak-ng stresses them.

## Voicing between words (2026-12-25)

`з із без через` are voiceless before a voiceless consonant (`з тобою` s t̪obˈoju), as з- inside a word; `від` and `під` keep their д.

## 2027-01-01: words, short forms and loans

- Stress of 700 more forms (taken out again, see below).

WikiPron, development words (41,346; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 99.0% | 99.7% |
| now | 99.0% | 99.7% |

## Where the stress comes from (2027-01-01)

The tables of this language were made again, after a check of their sources.

- **Taken out.** About 1,400 rows of `data/uk_stress_hand.tsv` that had been added since version 0.3.0 and never released. Some had been looked up in an online dictionary that gives
  no licence for its material, the others followed a list of Wiktionary stresses. The file is the one of version 0.3.0 again.
- **Counts over Wiktionary** (`data/uk_stem.tsv`, `data/uk_suffix.tsv`) are those of version 0.3.0 without the 9,901 keys that were whole words.
  What remains is in [data-files.md](../data-files.md#what-the-ukrainian-counts-still-hold).
- **Two dictionaries** are used whole: Holoskevych, *Правописний словник* (Kharkiv 1929), 577,695 forms in `data/uk_holoskevych_forms.tsv`, and Hrinchenko (1907-1909),
  839,214 forms in `data/uk_hrinchenko_forms.tsv`. These are the printed forms and those inflected from them (`tools/uk_holoskevych.py`, `tools/uk_hrinchenko.py`) by the rules of Stephan
  Smal-Stockyj's *Ruthenische Grammatik* (1913). They are asked after the word starts and before the endings, the newer one first. Where a start is known the dictionaries would lose: read first, 39 fewer
  of the 19,524 words below are right. Holoskevych is public domain in the United States and the European Union by our reading, **in Ukraine probably protected until the end of 2059**;
  the file can be emptied (NOTICE).
- **Rules.** The future in *-тиму, -тимеш* has the stress of the infinitive. A verb with a prefix that no table knows has the stress of the verb without it (*розказа́ти* as *каза́ти*),
  not with *ви-*. An unknown verb in *-ити, -ути* with *ви-* is stressed on the prefix (67 of 72 such verbs of Holoskevych), but for *вихо́дити, виво́дити, виво́зити, вино́сити, виго́нити*;
  *прові́в, прині́с* keep the stress of *вів, ніс*, and *пи́шеться* that of *пи́ше*.

Against version 0.3.0, development words, reference Wiktionary. Words of this set were looked at, so it is no test score:

| | 9,000 most frequent words, better / worse | 30,000 most frequent, better / worse | uses in Tatoeba sentences, better / worse |
|---|---|---|---|
| counts of 0.3.0 alone | 0 / 0 | 0 / 0 | 0 / 0 |
| with the dictionary as first inflected (671,080 forms) and the future in *-тиму* | 6 / 1 | 44 / 7 | 87 / 0 |
| those counts with both dictionaries and all rules (not shipped) | 81 / 3 | 381 / 16 | 1,694 / 23 |
| **without the 9,901 whole words, with both dictionaries (ships)** | 83 / 25 | 387 / 180 | 1,709 / 755 |
| the same without the list of words left out of Holoskevych | 84 / 38 | 390 / 214 | 1,714 / 1,178 |
| the same without Holoskevych | 18 / 81 | 96 / 371 | 434 / 1,794 |
| the same without either dictionary | 3 / 162 | 18 / 707 | 230 / 9,110 |
| counts with limits, both dictionaries first (does not ship) | 116 / 42 | 536 / 303 | 2,361 / 1,976 |
| counts with limits, Hrinchenko first, state of commit `3d707a4d` (never shipped) | 101 / 72 | 430 / 514 | 1,439 / 4,323 |
| the same, but an unknown word always stressed on the last syllable but one | 93 / 274 | 410 / 1,058 | 1,323 / 12,182 |

The two rows with limits above the last stress a word that no table knows on its last syllable before a consonant (*адвока́т*), else on the last but one. The program that ships always takes
the last but one, which is better with its counts.

The dictionaries give the stress of their time. Words whose stress has moved (*високи́й, після́*), or whose frequent reading is another word, are left out as far as they were noticed (`MODERN` in the two
tools). They were noticed on the development words and sentences of this table, so its numbers flatter; the row without the list shows by how much.

Right stress of the 19,524 most frequent development words that Wiktionary has (words alike \| by frequency):

| | version 0.3.0 | now |
|---|---|---|
| the program as it ships | 96.2 \| 98.4 | 97.2 \| 99.0 |
| the same without Holoskevych | | 94.8 \| 97.9 |
| tables only, words in the counts (main at `107aac96`: whole words in the counts, Hrinchenko alone) | 91.1 \| 84.6 | 94.4 \| 90.5 |
| tables only, the word and its family not in the counts (the same state) | 74.9 \| 74.3 | **81.3 \| 82.2** |

The last line is the held-out figure of that state; the dictionary is whole there, as it is another source than the reference. It was not measured again. For a word whose family is not in the
dictionary either, it is the 74.9 %.
