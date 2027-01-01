# Amharic (`am`)

Rules only (`src/am.rs`), no lexicon or model. Input is Ge'ez script (fidel);
output is plain IPA.

## Accuracy vs Wiktionary (WikiPron `amh_ethi_broad.tsv`, 478 entries)

`tools/am_eval.py` (the gold file is CC BY-SA and is not in this repository;
it is used for evaluation only). Fidel does not write gemination and, without
the optional packs, the engine predicts it in one form only (the second radical
of a triradical perfective 3sg verb, three first-order letters: `ሰበረ səbːərə`),
so the headline removes the length mark from the gold. The gold lists many vowel-initial words twice, with and without an
initial glottal stop; the engine writes none, so the second row leaves `ʔ`
unscored.

| scoring | PER without gemination | PER with gemination | word accuracy without gemination |
|---|---|---|---|
| as written | 6.8% | 14.3% | 71.5% |
| glottal stop unscored | 3.3% | 11.1% | 87.9% |

7.5% of the gold phones carry a length mark (188 of 2 522), which is the whole
gap between the two PER columns. The gold is small and holds citation forms
only, so these numbers say little about inflected words in running text: no
gold word ends in one of the suffixes `-ን -ም -ኝ -ህ -ሽ` after a consonant, so
rule 4 below is not scored by it.

There is no espeak-ng column: espeak-ng was not run for this language.

What is left with gemination and `ʔ` set aside is almost all `ɨ`: 19 gold `ɨ`
the rules do not write and 7 they write where the gold has none. Most of the
missing ones sit before a long consonant (`ምሽት` gold `mɨʃːɨt`, ours `mɨʃt`),
which the spelling does not show.

## Notation

* Vowels: `ə u i a e ɨ o` (the seven orders). No stress marks, no length.
* Ejectives carry the modifier apostrophe `ʼ` (U+02BC): `pʼ tʼ kʼ sʼ ʧʼ`.
* Labialized consonants carry `ʷ`: `kʷ ɡʷ kʼʷ hʷ`, and the eighth form of any
  row (`ሏ` → `lʷa`).
* Affricates are folded to `ʧ ʤ` like every other language (`fold.rs`). Only
  the affricate letters `ች ጅ ጭ` give them: a plain `t` or `d` is never left
  next to `ʃ`, `ʒ`, `z` or a word-final `s`, so `ʦ` and `ʣ` do not occur.
* `ሀ ሐ ኀ ኸ` → `h`; `ሰ ሠ` → `s`; `ጸ ፀ` → `sʼ`; `አ ዐ` are vowel carriers.

## What the module does

1. **Letters.** A fidel is consonant row x vowel order, read from its code
   point. The first order of the gutturals `ሀ ሐ ኀ አ ዐ` is `a`, not `ə`.
   `tests/am_fidel.tsv` lists the reading of all 326 letters.
2. **Vowel carriers.** `አ`/`ዐ` give their vowel with no glottal stop at the
   start of a word; inside a word after a vowel the hiatus is written `ʔ`
   (`ሰዓት` → `səʔat`).
3. **Epenthetic `ɨ`.** A sixth-order letter is a bare consonant. Syllables are
   built left to right as (C)V(C), with CVCC only at the end of the word. A
   bare consonant after a vowel is a coda. After a consonant, or at the start
   of the word, it opens a syllable and takes `ɨ` (`ትምህርት` → `tɨmhɨrt`). The
   last consonant of the word joins the coda when sonority does not rise
   (`ልብስ` → `lɨbs`, `አንድ` → `and`); otherwise `ɨ` goes between the two
   (`ክፍል` → `kɨfɨl`, `እግር` → `ɨɡɨr`). Three consonants between vowels
   (`V C1 C2 C3V`) are split where the sonority falls more from coda to onset,
   or after `C1` when all three are obstruents: `አፍንጫ` → `afɨnʧʼa`, `እግርጌ` →
   `ɨɡɨrɡe`, `ንግሥቶች` → `nɨɡɨstoʧ`, but `እንግሊዝ` → `ɨnɡɨliz`, `እርምጃ` →
   `ɨrmɨʤa`. Behind a one-letter preposition or `ባለ ስለ ወደ በየ` that contact alone decides
   (`የምርጫ` → `jəmɨrʧʼa`, `በቅርቡ` → `bəkʼɨrbu`). Inside a stem `C1ɨ` is taken only
   where `C2` is a nasal or `w`, a sibilant before `t`, or a liquid after `h`, `w`, `ɨ` or `i`;
   elsewhere the verb pattern `C1C2ɨC3` stands (`አድርጎ` → `adrɨɡo`, `መፍትሄ` →
   `məftɨhe`, `ተሰብስቦ` → `təsəbsɨbo`). A word-final pair that can stand as a
   cluster is kept, and the consonant before it takes the vowel (`ስምንት` →
   `sɨmɨnt`). A bare consonant before `ɲ` + vowel takes `ɨ` (`አማርኛ` →
   `amarɨɲa`). `h` does not open a cluster (`እኅት` → `ɨhɨt`).
4. **Suffixes.** `n m ɲ h ʃ` never close a word-final cluster. After a
   consonant they are nearly always the suffixes `-ን -ም -ኝ -ህ -ሽ`, which
   take `ɨ`: `ያለውን` → `jaləwɨn`, `ወይም` → `wəjɨm`, `አይችልም` → `ajʧɨlɨm`,
   `ቤትህ` → `betɨh`, `ስምሽ` → `sɨmɨʃ`, `ይስጥልኝ` → `jɨstʼɨlɨɲ`. Words whose stem
   ends in such a cluster are listed in the source (`CLUSTER`), each with
   where its reading comes from: `ዓይን` → `ajn`, `ሕልም` → `hɨlm`, `ፊልም` →
   `film`, `ወይን` → `wəjn`, `እውን` → `ɨwn`, loans and names that end in a
   cluster in their own language (`ዲዛይን`, `ኦንላይን`, `ታውን`, `ታይም`, `ቢትኮይን`),
   and forms of type A verbs whose last radical is `m` (`የሚገርም`). A listed
   word may follow a one-letter proclitic `የ በ ለ ከ` (`የዓይን` → `jəʔajn`); a
   longer word that only ends the same way is read by the rule (`ያህልም` →
   `jahlɨm`).

   **Perfective endings.** The subject endings of the perfective are bare
   consonants, not these suffixes: 1pl `-n`, 2fsg `-ʃ`, 2msg `-h` (`ሰበርን`
   *säbbärn*, `ሰበርሽ` *säbbärš*), while the accusative is `-(ə)n`, the
   possessives are `-(ə)h` `-(ə)š` and the object suffixes `-(ə)ñ`
   `-(ə)llən`. The script does not tell a perfective stem from a noun
   (`ነገርን` is "the thing" and "we told"), so 33 verb stems are listed in the
   source (`PERF`). A listed stem, alone or after a verbal prefix (`የ ከ እየ
   ስለ እንደ እስከ`, the negative `አል`), followed by `ን ሽ ህ`, is read by sonority
   alone: `ነበርን` → `nəbərn`, `ስለነበርን` → `sɨlənəbərn`, `ካልን` → `kaln`,
   `ነበርሽ` → `nəbərʃ`, `አደረግሽ` → `adərəɡʃ`; `-h` joins only `l` and `r`
   (`ነበርህ` → `nəbərh`). A noun keeps the suffix reading (`ሀገርን` →
   `haɡərɨn`, `መኖርን` → `mənorɨn`), and so does the benefactive (`ይስጥልን` →
   `jɨstʼɨlɨn`).
5. **Stems.** Where `ɨ` stands next to a long consonant, the script does not
   show it and the syllabifier misplaces it once a suffix follows. Three
   stems are listed in the source (`STEMS`) and keep their shape: the
   numerals `አምስት` `ስድስት` `ስምንት` (`አምስተኛ` → `amɨstəɲa`, `ስድስቱ` → `sɨdɨstu`,
   `ከስምንት` → `kəsɨmɨnt`), `ትልቅ` (`tɨlɨkʼ`, `ትልቁ` → `tɨlɨkʼu`), and
   word-initial `ክርስት-` (`ክርስቶስ` → `kɨrɨstos`, `ክርስቲያን` → `kɨrɨstijan`, as
   in `ቤተክርስቲያን` → `betəkrɨstijan`).
6. **No false affricates.** A bare `t` directly before `ʃ`, a bare `d` before
   `ʒ` or `z`, and a bare `t` before a word-final `s`, takes `ɨ`: `ቤትሽ` →
   `betɨʃ`, `ቤትሻ` → `betɨʃa`, `ቤትስ` → `betɨs`. Left next to each other the
   two would be folded into one affricate and `ቤትሽ` would read like `ቤች`
   (`beʧ`).
7. **Punctuation.** Ethiopic punctuation maps to the kept marks: `።` → `.`,
   `፣ ፤ ፥` → `,`, `፦` → `:`, `፧` → `?`, `፡` → space. The typed substitutes
   are read the same way: `፡፡` and `::` are a full stop, `፡-` and `:-` are
   `፦`. Parentheses, dashes and `;` become a comma. A `.`, `,` or `:` right
   after another mark is dropped (`?.` → `?`). A mark never stands alone:
   marks before the first word are dropped, and a mark after something that is
   not read goes to the word before it.
8. **Inside a word.** Quotation marks and apostrophes are deleted. The
   combining marks U+135D–U+135F (gemination and vowel length) and
   U+0300–U+036F are deleted too, so they do not split the word; the
   gemination they mark is not written out. A hyphen is a word boundary
   (`ሥነ-ሥርዓት` → `sɨnə sɨrat`).
9. **Numbers and symbols.** Digits are read as Amharic numbers through the
   shared number code (`1,000` → `አንድ ሺህ`, `2.5` → `ሁለት ነጥብ አምስት` with the
   fraction digit by digit, `3:30` → `ሦስት ሠላሳ`). `%` is `በመቶ`, `$ € £` are
   `ዶላር ዩሮ ፓውንድ` after the amount, `&` is `እና`, `°` is `ዲግሪ`. A prefix or a
   suffix written against digits is one word with them, read like the
   spelled-out form: `በ5` → `በአምስት`, `5ኛ` → `አምስተኛ`, `9ኛ` → `ዘጠነኛ`, `2ቱ` →
   `ሁለቱ`, `10ሩ` → `አሥሩ`. The prefixes are `በ ለ ከ የ እስከ`; the suffixes are the
   ordinal `ኛ` (`ኛው`, `ኛዋ`), the definite form (`ቱ`, `ቷ`, `ኙ`, `ሩ`), the
   plurals `ዎቹ` / `ዎች` and the clitics `ን ም ና`. Any other word next to
   digits is read on its own: `10ሺህ ብር` → `asɨr ʃih bɨr`, `5ሰዎች` → `amɨst
   səwoʧ`, `2015ዓ.ም` → `hulət ʃih asra amɨst a. m`.
10. **Inline tags.** Ethiopic punctuation right after a tag stays with it:
   `ሰላም [laughs]። ዓለም` → `səlam [laughs]. aləm`.

The rule for `ɨ` and the cluster table are engineering choices tuned on the
gold above, not taken from a published description.

## Known gaps

* **Gemination is lexical and unwritten.** By default the output never
  contains `ː`; the optional layer below adds it where a model or a table
  says so.
* **`ɨ` is decided on the written word.** A one-letter prefix is syllabified
  with its stem (`በትምህርት` → `bətmɨhɨrt`, where careful speech keeps the
  stem's `tɨm-`), and a final pair of obstruents is always a cluster (`ነጥብ` →
  `nətʼb`).
* **A final `n m ɲ h ʃ` after a consonant is read as a suffix** unless the
  word is listed. A perfective form of a verb outside `PERF` gets an `ɨ` it
  does not have (`ዘመርን` → `zəmərɨn`, "we sang"), and so does a loanword or
  name outside `CLUSTER` (`ኤርላይን` → `erlajɨn`). A word with two readings takes
  the commoner one: `ነገርን` and `ላይን` are read as noun + accusative, not as
  "we told" and *line*. `መርህ` comes out `mərɨh`; no pronunciation was found
  for it.
* **`ትንሽ` is `tɨnɨʃ`**, with the `n` long in speech (*tənnəš*), which needs
  the vowel before `ʃ`. Wiktionary's entry romanizes it `tənš` and has a
  sound file but no transcription. The reading was not re-checked against a
  printed dictionary.
* **Other words with `ɨ` next to a long consonant** are not in `STEMS` and
  keep the syllabifier's reading: `እጅግ` → `ɨʤɡ`, `ድርጅት` → `dɨrɨʤt`, `ምግብ` →
  `mɨɡb`, `ይችላል` → `jɨʧlal`. `ማግኘት` → `maɡɨɲət` keeps the `ɨ` of the long
  `ɲ` rule. No citable pronunciation was found for these, so none was added.
* **The ordinals.** `አምስተኛ` follows the cardinal (`amɨstəɲa`). Wiktionary's
  pronunciation of that one word is `amstəɲːa`, but the same entry derives it
  from `አምስት` *ʾamməst* + *-äñña*, its pronunciation of the cardinal is
  `amːɨst`, and its entry for `ስድስተኛ` is `səddəstäñña`: the long consonant
  cannot stand before another consonant without the vowel.

## Check of the suffix rule on running text

Every word that rule 4 reads differently from plain sonority was judged by
hand in a 240 000-word sample of running text (7 100 such words, 2 400
distinct). Share of words read correctly, with the words that could not be
judged (garbled or of unknown pronunciation, 75 in all) left out:

| ending | words | suffix rule alone | with `CLUSTER` and `PERF` |
|---|---|---|---|
| `-ን` | 3 625 | 96.7% | 99.8% |
| `-ም` | 2 264 | 99.2% | 100% |
| `-ህ` | 248 | 99.5% | 100% |
| `-ሽ` | 284 | 93.4% | 100% |
| `-ኝ` | 87 | 100% | 100% |

The last column is measured on the words the two lists were built from, so it
says that these words are now read correctly, not how well the lists cover
other text. Without the lists, the misses of the suffix rule were perfective
forms (`ነበርን`, `ካልን`, `ነበርሽ`) and loans (`ታውን`, `ዲፋይን`); after `ይ` the rule
alone was right for only 48% of the `-ን` words, because most words in `-ይን`
in that sample are loans (*line*, *coin*, *-tine*). `መርህ` (17 words) is
among the unjudged: if its reading is `mərh`, the `-ህ` row is 92%.
* **Abbreviations: a closed list only.** `src/am_abbr.tsv` (72 keys: titles, offices, units, `ዓ.ም.`,
  `ት/ቤት`, `ወዘተ`) is expanded to the words it stands for; `.` and `/` are interchangeable as typed and the dot
  after a dotted abbreviation is part of it. Anything not on the list is read as before (`ሰ/ሀ` → `sə ha`). A
  prefix written against an abbreviation (`በአ.አ`) is not recognised.
* **Only the Ethiopic block is read** (U+1200–U+135A). Letters of the Ethiopic
  Supplement, Extended and Extended-A blocks (Sebat Bet, Me'en, Bilen and
  other languages) are skipped without splitting the word.
* Latin-script words inside Amharic (and Tigrinya) text are read by the English
  engine, as in the other non-Latin-script languages (`Google`, `December`,
  `iPhone`); fidel written against a Latin word is split from it (`Googleን` →
  `Google ን`). Other scripts are skipped, not read. Ethiopic numerals (`፩ ፪ ፻ ፼ …`) are converted to their value and read like digits (`፬፻፸፭` → 475, `፭ኛ` → `አምስተኛ`).
* A minus sign before a number is read, `-5` and `−5` → `ማይነስ አምስት` (the word:
  Unicode CLDR, annotations of `-`); a hyphen between numbers is a boundary
  (`1-2` → `አንድ ሁለት`). Symbols without a word here (`+ = @`, other currency signs) are skipped.
  Dates are not recognized: `12/03/2021` is read as three numbers.

## Long consonants in verbs

`src/eth_verbs.rs` with `src/am_verbs.tsv`, compiled in; about 440 roots. Which consonant of a verb is long depends on the type of the
verb, and most forms do not show the type: `ይሰብራል` jɨsəbral, but `ይፈልጋል` jɨfəlːɨɡal. Other forms of the same root do: the infinitive is
`መስበር` in type A and `መፈለግ` in type B.

1. Every letter is split into consonant and vowel (as in FIDEL, Reda and Pinter, arXiv 2611.20216).
2. Prefixes, endings and vowels are taken off, which leaves the root. A shorter root wins when it is attested and more frequent (the
   condition of SPLINTER, arXiv 2503.14433), so `ተሰጠ` is `ሰጠ` with a prefix.
3. The type of a root is read off the forms that show it, counted over running text (`tools/am_verb_table.py` makes the table from the
   counts; the corrections by hand are listed there with their reasons).
4. A template per type and tense marks the long consonants. A letter is marked only when every reading of the word marks it.
5. The present ends in a long `l` (`እፈልጋለሁ` ɨfəlːɨɡalːəhu, `ይሰብራሉ` jɨsəbralːu), and `-አቸው` `-አችሁ` have a long `tʃ`.
6. Words that only look like a verb are left alone: `ነገርን` *thing* (object) beside `ነገረ` *told*, `ሰላም`, `ቀናት`, `ወራት`.

No root, type or word form comes from Armbruster's verb tables (GFF Data Archive, CC BY-SA 4.0). They were used, with the other marked words
named below, to choose the thresholds for the types, to correct templates of derived stems and to score.

Scored with one fifth of the roots held out and scored once. The marked words are Armbruster's conjugation tables, the hand-marked lists of
the GFF Data Archive and Wiktionary romanisations ("by hand"), and for the larger part the Amharic Gemination Lexicon v3, which an analyzer marked:

| roots | size | marks that are right | long consonants found | by hand only: right | found |
|---|---|---|---|---|---|
| seen while the rules were written | 6,282 marks | 96.4% | 95% | 91% of 1,337 marks | 88% |
| held out | 2,429 words | 94.8% | 98% | 94% of 312 marks | 92% |

Steps 5 and 6 and the roots `ሰጠ ቀረ ለየ ፈጀ` came after the held-out score, from the grammars and a look at the 420 most frequent marked words, and are not in it. The
earlier optional rules (`am-verbs.tsv`) find 27% of the long consonants with 92.5% right. The word table and the verb types are used
in this order: `am-gem.tsv`, these rules, `am-verbs.tsv`, then the suffix rules on top. `POLYG2P_AM_GEM=0` switches all of them off.

### The simple stem in Praetorius 1879

The 28 verb templates without a prefix or infix of a derived stem, compared with Franz Praetorius, *Die amharische Sprache*, Halle 1879
([scan](https://archive.org/details/dieamharischespr00prae_0)). He gives the vowels of every form, but says that the script has no sign for a long
consonant and that he can state nothing systematic about it (§ 23 e). What he says on length comes from his stem classes (type A is his
Grundstamm, B Steigerungsstamm, C Intensivstamm) and from the spellings of Lefebvre's glossary, which he does not trust (§ 23 e).

| forms | paragraph | length |
|---|---|---|
| A: perfect, present, jussive | § 178 a | no rule; perfect *nabbarè* § 176 f, but *thebsè* § 178 a |
| B: perfect, present | § 178 b | the middle consonant of this stem is doubled (§ 192 c): agrees |
| A and B: gerund | § 202 a | *guedelo*, *derso* against *lemmeno*, *fallego*: agrees |
| A, B, C: infinitive | § 204 a | B doubled as above; nothing on A |
| agent noun | § 205 a, c | nothing |
| C: perfect, present, gerund | § 178 c, § 202 a | gerund *gardo* agrees; the **present differs**, see below |
| four consonants (Q) and repeated consonant (R): perfect, present | § 178 d, § 184 a | *melekketè*, *theqelelè*, *isanatteqal* agree, *qataqetè*, *isebesebal* do not show it |
| last consonant lost (U): perfect, gerund | § 202 f | *bakka*, *wazza*, *theffa* against *beko*, *wouzo*, *theffo*: agrees |
| last consonant lost (U): present | § 195 a, § 200 c | one spelling **differs**: *iress* "forgets" |
| last consonant lost: infinitive | § 204 e, h | nothing |
| `ሰጠ` (E) | § 200 | nothing |

* Type C: from forms in which two equal consonants fall together, § 193 b concludes that the middle consonant of this stem is short. The
  templates have it long in the perfect and the present (`ማረ፟ከ`, `ይማር፟ካል`), as the marked words do.
* No transcribed example was found that decides types W (`ለካ`) and S (`ሰናበተ`) or the gerund of four consonants.

## Optional gemination layer (`am-gem.tsv`)

Off unless the table is present; without it the output is byte-identical to
the rules above. The table is an optional data pack (CC BY-SA 4.0, see
`NOTICE`), outside the wheel. It is looked up in the data directory;
`POLYG2P_AM_GEM=0` switches the layer off.

* `am-gem.tsv`: `word<TAB>word with U+135F after each long letter`. A word found
  in the table (after the one-to-one homophone fold ሠ → ሰ, ጸ → ፀ, ዐ ዓ ኣ → አ,
  the h rows → ሀ) gets its marks; every other word keeps the plain reading.
  Nothing is predicted: there is no model.

Guards, applied everywhere: a letter is never long word-initially, on a vowel
carrier (`አ ዐ`), on `h`, or as a word-final bare letter.

Syllabification with a long consonant (`am::word_gem`): **R1** a bare
consonant directly before a long one takes `ɨ` (`ሀብታምነት` → `habtamɨnːət`);
**R2** a long bare consonant that is not word-final takes `ɨ` (`ምሽት` →
`mɨʃːɨt`, `አምስት` → `amːɨst`), except before a glide (`ኢትዮጵያ` →
`itjopʼːja`, where the gold has no `ɨ`). `ː` follows the whole consonant
(`tʃʼː`, `lʷːa`). The stem table is skipped when a flag falls on a stem letter
or the letter after it. With the gold's own length marks as flags the phone
error without gemination is 6.84 %, the same as with no marks.

### Verb rules (`am-verbs.tsv`)

A second optional pack, looked up in the same data directory and switched off by the same
`POLYG2P_AM_GEM=0`. Words the word table lists keep the table's marks (even none); the rules only see the
others. Without the file nothing changes (byte-identical to the table-only reading).

* The pack holds a root list (the consonants shared by the cells of each Armbruster verb, 375 roots of 3 or 4
  radicals) and templates: a cell of the verb table (perfect, imperfect, jussive, imperative, ...) with the
  radicals as variables, and the letters that were long in at least 90% of the verbs sharing it (at least 8
  verbs, Wilson lower bound 0.80). Where the verb classes differ the template marks nothing: type A and type B
  verbs differ in the imperfect (`ይሰብራል` unmarked), the perfect `ሰበረ` and the passive perfect `ተሰበረ` agree.
* A word is read after stripping `የ በ ለ ከ ስለ እንደ እስከ ወደ እንዲ` + `አል እየ` (or the person-replacing `ሲ ሚ አይ እንዲ
  እንዳይ`, which stand in for the `ይ` of the imperfect) in front and an object / clitic chain behind; the person
  endings of the last radical come from a closed table. The root must be in the list. When two readings
  disagree nothing is marked.
* Held-out roots (root folds the templates never saw; 117 roots, 624 marked types): per-type precision 92.5% on 429
  types with a reference (H, F, K, ARM, plus an analyzer-labelled lexicon, evaluation only), 90.8% against the hand
  lists and Wiktionary alone (119 types, lower bound 84%); recall 27% of the long positions on the types a held-out
  root reaches. Fewer than a third of the long letters of the verb forms are found; the rest stay plain.
* `src/bin/am_verbs_check.rs` prints the marks of a word list for the parity test against the Python reference
  that built the pack: 100,761 words, 2,975 marked, 0 differences.

### Suffix rules (`am-suffix.tsv`)

A third pack (`packs/am-suffix.tsv`), looked up in the same data directory and switched off by the same
`POLYG2P_AM_GEM=0`. It is hand-written (Apache-2.0, no third-party data), so the Python wheel ships it
(`tools/bundle_wheel_data.py`) while the two CC BY-SA files stay out. Words the word table lists keep the table's marks;
for the others the suffix rules are added to the verb rules. Without the file nothing changes.

* A rule is a closed suffix string, the letters of it that are long, the vowel of the letter before it (or, for the
  possessive `-aččäw`, a short letter set plus a noun-only test: no verb prefix after any reading of the leading
  prepositions) and the clitic tails that may follow. The marks stay inside the suffix. Rules: conjunction `-nna`
  (`ና`), `-nnät` (`ነት`), `-ñña` (`ኛ`, `ኞች`, `ኞቹ`), `-aččɨn` / `-aččäw` after a plural or a noun (`ችን`, `ችው`, `ችም`,
  `ቹ ቿ ቼ ቻችን ቻቸው ቻችሁ` after an `o` letter, `ቸው` after `ታ ያ` in a noun). Not marked: `ቸው` / `ችሁ` after other
  letters (verb objects read short in the analyzer reference), `ችና` (the hand lists mark only the final `ና`), nouns
  built on verb roots (no template reached the 90% / Wilson 0.80 bar from the free references, so none ships).
* `X` lines list words that end in a rule's suffix as part of the stem, bare or after a preposition: place and
  personal names in `-ና` (`በቻይና` `bəʧajna`, `አርጀንቲና`, `ካሮሊና`) and nouns such as `ፈተና`, `ጤና`, `ዜና`, `ቡና` keep
  their single `n`; the conjunction `-nna` is marked everywhere else (`ሰላምና` `səlamɨnːa`).
* Fresh test (stems the rules were not tuned on, md5 folds 7-9, scored once): 2,879 marked types with a reference, per-type
  precision 98.4% (Wilson lower bound 97.9%); against the hand lists and Wiktionary alone 96.0% on 496 types.
  Running text: marks per 100 consonants 1.11 (table + verb rules) -> 2.58.
* `src/bin/am_suffix_check.rs` prints the marks of a word list for the parity test against the Python spec of the
  pack: 97,276 words, 14,231 marked, 0 differences.

### What was checked

The marks the table puts on the words of a pool of Amharic sentences (449
distinct words) were compared with an independent reference built from other
sources: every one of the 449 words agrees (100 %, 99.2 % lower Wilson bound
per word). The table was built from part of the same sources, so for the words
it was built from this is a consistency check, not an unseen-word test. Words
outside the table are not marked at all; the layer adds no guess for them.

## 2026-12-22

No letter rule changed. A clock time typed with the Ethiopic word space (`10፡30`) is read like `10:30`; `እ.ኤ.አ.`, `ኪ.ሜ.` and a few
more abbreviations are read. The abbreviations of place names (`ቅ.ቀ.`) are not.

## 2026-12-25: frequent words

- Everyday words have their long consonants without the optional table (እኛ, ሁሉ, ስድስት, አዲስ, አለ, አይደለም).

## 2026-12-31: long consonants of nouns

By rule: mutual nouns with a doubled middle consonant (`ውይይት` wɨjɨjːɨt, `ቁጥጥር`; not `ምክክር`, `ክፍፍል`, `ስምምነት`), nouns of manner (`አመራር` amːərar, `አፈፃፀም`) and nouns of
the shape CɨCːaCe (`ውሳኔ`, `ስያሜ`; not `ቅዳሜ`). `ይውል` jɨwɨl and `እቅድ` have a ɨ before the last consonant. These rules were first seen in the output of HornMorpho 5.3.6
(Gasser, GPL-3.0; none of its files is included). Recordings (below) have the long consonant in 69 of 72 mutual nouns, 56 of 59 nouns of manner and 13 of 13 in -e; `አመታት`
"years" is short there and is left out. 48 words that rested on HornMorpho alone were deleted on 2027-01-01: 35 keep their reading through recordings, rules or the net,
13 lost a long consonant (`ክስ`, `ክሱ`, `ድጋሚ`, `አማራጭ`, `አማራጮች`, `ልክ`, `ግፊት`, `ቅነሳ`, `ምደባ`, `ድንጋጌ`, `ደስታ`, `ወለድ`, `በደል`). For `ደስታ` 59 recordings are clearly short
and the hand-marked lists have a long s; it is unmarked until a source settles it.

## 2027-01-01: long consonants measured in recordings

The script does not write them, and the open word lists that mark them are share-alike. 13,039 recordings of read sentences (Dataset.ET Amharic Speech v0.2.0, CC BY 4.0) have 33,000 different words;
10,032 spellings were recorded three times or more. An aligner trained on these clips finds the consonants, a small classifier on the states of w2v-BERT 2.0 tells long from short. It was
taught with consonants whose length the grammar gives (verb patterns, endings). `data/am_heard.tsv` has the 2,043 words where the recordings add something to the rules or overrule
the net; the other words go to a net of 72,000 weights that learned the same scores from the spelling (`data/am_length.bin`, 81 KB, `src/am_length.rs`). Both only add long consonants. Tools: `tools/am_length`.

Scored once, after words, net and limits were fixed, on the fifth of the hand-marked lists of the GFF Data Archive (words, names, verb tables; CC BY-SA 4.0, measuring only) that was
held out by hash. The limits come from the other four fifths. Older verb rules had been tuned on the whole lists, so the "before" column is not free of these words; the gain is.

| held-out words | words | long consonants right, before | now | found, before | now | words with every length right, before | now |
|---|---|---|---|---|---|---|---|
| all | 2,558 | 94.0% | 93.6% | 38.5% | 47.8% | 56.2% | 62.2% |
| recorded three times or more | 184 | 92.7% | 94.8% | 38.9% | 84.0% | 55.4% | 86.4% |
| not | 2,374 | 94.0% | 93.4% | 38.4% | 45.1% | 56.3% | 60.3% |
| used 100 times or more in free text | 212 | 91.2% | 93.2% | 34.9% | 64.4% | 53.3% | 73.1% |

Counted by use in free text, 81.0% of the running words of these lists have every length right (65.5% before). The last consonant of a word is not counted: its length is not heard well
enough, and the net leaves it alone. So a word outside the recordings still has about half of its long consonants unmarked.

Not marked although the recordings sound long: `እንደ` ɨndə and its forms, `ሰጥቶ` sətʼto and `ወጥቶ`; b d g ʤ beside n or m needs stronger evidence. Words with p, v or ʒ (foreign)
do not go to the net. Names cannot be told from other words in this script: of 28 foreign names and 21 abbreviations none changed, of 59 loanwords two (`ኮሌጅ` kolːeʤ, `አካዳሚ` akːadami).
In 1.94 million words of free text 10.8% of the words read differently; the 300 most frequent changes were looked through.

Speed on one thread, 10,000 sentences of 42 words on an Apple laptop: 3,400 to 3,800 sentences a second (3,200 to 3,500 before: lengths of a word are now remembered), espeak-ng's
C library 11,200 to 11,700: about a third of the speed of espeak-ng.

## Agreement with HornMorpho (2026-12-31)

Agreement with HornMorpho 5.3.6 on frequent words for which it has one reading with the same consonants, nouns, adjectives, numbers and other small classes; measured before the changes
of 2027-01-01, with the 48 words that came from it:

| frequent words | words | all lengths the same, before | 2026-12-31 | long consonants found, before | 2026-12-31 | of ours the same |
|---|---|---|---|---|---|---|
| looked at while the rules were written | 2,012 | 76.1% | 82% | 55% | 66% | 94% |
| not looked at, not used for the rules | 2,068 | 75.9% | 79.1% | 54.2% | 60.5% | 93.4% |

Without the words and rules that came from it the two rows were 76.7% and 76.3%. HornMorpho writes a long consonant also at the end of a word (`-ም`, `ሁለት`, `-ዋል`), where this
reading has none; many of the remaining differences are these.
