# Tigrinya (`ti`)

Rules only (`src/ti.rs`), no lexicon or model. Input is Ge'ez script (fidel); output is plain IPA. It is Amharic's
engine ([am.md](am.md)) with the Tigrinya reading of the letters; the fidel table, the punctuation pass and the sentence
pass are `am.rs`'s.

## What differs from Amharic

1. Rows: `ሐ` `ħ`, `ዐ` `ʕ` (a consonant, not a vowel carrier), `ኸ` `x`, `ቐ` `xʼ`, `ቘ` `xʼʷ`, `ዀ` `xʷ`; `ኀ` stays `h`.
2. First order `ɐ`, and no guttural takes `a` there: `አ` `ʔɐ`, `ኣ` `ʔa`, `ሐ` `ħɐ`, `ዐ` `ʕɐ`.
3. The glottal stop is written word-initially too (no Tigrinya word starts with a vowel); a final bare `እ` after a vowel is `ʔ` only.
4. `n m x ʃ` (the suffixes `-ን -ም -ኽ -ሽ`) never close a final cluster, and neither do `tʃ ħ ʕ ʔ xʼ sʼ z`, which the gold writes
   with `ɨ` before them (`ሓርሽ ħarɨʃ`, `መፍትሕ mɐftɨħ`); a guttural (`h ħ ʕ ʔ`) opens none. The Amharic cluster word list and the
   perfective endings are not carried over.
   A bare `x` takes the vowel before it (`ንስኻ nɨsɨxa`, `ፍሽኽታ fɨʃɨxta`; five of five dev words, none the other way).
   A bare velar fricative (`x xʷ xʼ xʼʷ`) after a sixth-order `ɨ` does not close a syllable before a bare guttural (`ʔ ʕ ħ h`) that is
   not the last letter: `ዝኽእል zɨxɨʔɨl`, `ይኽእል jɨxɨʔɨl` (a native rater's report; the rule is fitted to that one pattern, see below).
   The sixth-order `እ` is a bare `ʔ` like any bare consonant (`ምእሳር mɨʔsar`), and a carrier with a vowel keeps its stop after a
   consonant (`መልኣኽ mɐlʔax`).
5. Proclitics for the three stems kept from Amharic's `STEMS` list: `ን ብ ዝ ከ ዘ` (`ክልተ`, `ሽድሽተ`, `ኤርትራ`).
6. ASCII digits are read as Tigrinya number words: the parts of a compound number each take the coordinating `-ን` (`ሱሳን ክልተን` 62, `ሽሕን ትሽዓተ ሚእትን ሰማንያን ሓደን` 1981), a one-part number none (`ዓሰርተ ሓሙሽተ` 15, `ክልተ ሽሕ` 2000); a decimal point is `ነጥቢ` and the digits after it are read one by one (`3.14` `ሰለስተ ነጥቢ ሓደ ኣርባዕተ`); the thousands separator is the comma (`25,000`), and a dot separates thousands only when there are two or more of them (`1.250.000`) or one before `000` (`5.000`), so `3.141` is a decimal; `%` `$` `€` `£` `°` are `ሚእታዊ ዶላር ዩሮ ፓውንድ ዲግሪ`. A proclitic written against the digits (`ብ13`) keeps its vowel (`bɨ`); the same letter after them (`5ን`) is the suffix and does not. Ethiopic numerals (`፭`, `፳፻፱`) are read as the numbers they stand for; other symbols are not read.

Gemination is not written in fidel. It is predicted in verbs, nouns, adjectives and endings (next sections).
Spirantisation of `k`/`q` after a vowel is not written either and not predicted.

## Long consonants in verbs

The method is the one described in [am.md](am.md#long-consonants-in-verbs): `src/ti_verbs.tsv` lists about 540 roots with their type, and
the forms as templates. `tools/ti_verb_table.py` makes it: roots and types are read off word counts of free text, and the templates are written
from the conjugation described in the Wikipedia articles [Tigrinya verbs](https://en.wikipedia.org/wiki/Tigrinya_verbs) and
[Tigrinya grammar](https://en.wikipedia.org/wiki/Tigrinya_grammar). The rules, among them the length of the object endings, were corrected after
comparison with the output of an analyzer (HornMorpho, below); none of its data is in the table. Type A has a long middle consonant only in the present without an ending (`ይፈልጥ` jɨfɐlːɨtʼ, `ይፈልጡ` jɨfɐltʼu),
type B in every form (`ቀጸለ` kʼɐsʼːɐlɐ, `ይቕጽሉ` jɨxʼɨsʼːɨlu). The spelling of the present shows the type (`ይፈልጥ`, `ይቕጽል`).

* One spelling can be two verbs: `ሓለፈ` *passed* and *exceeded* (long `l`). A Tigrinya teacher's register of such pairs (Araya Kassa,
  arayakt.wordpress.com, in Tigrinya) lists 51. A root found with both types gets a mark only in the forms that show the type.
* `ኸ` and `ቐ` write a fricative, which is never long, so a reading that needs a long one is dropped.
* Object endings are long after `-ɐ` (`ፈለጠኒ` fɐlɐtʼɐnːi) and short after a plural subject (`ይፈልጡኒ`).
* The `ɨ` follows from the length: a long consonant has a vowel on both sides.

Compared with HornMorpho 5.3.6 (Gasser, GPL; comparison only) on frequent words that it reads as verbs:

| words | words with a mark: agree | words read as verbs, no mark: agree |
|---|---|---|
| used while the rules were corrected | 271 of 279 (97%) | 215 of 246 |
| other words, compared once with the rules frozen | 152 of 158 (96%) | 99 of 129 |

Most disagreements without a mark are type A forms such as `ገበረ` and `ሓለፈ`, for which HornMorpho lists only the type B verb, while the register
above gives both. The object endings were added after this comparison and are not in it.

Not covered: roots of four consonants and verbs that begin with a guttural in some forms.

## Long consonants in nouns, adjectives and endings (2026-12-31)

Rules from the tables of the two Wikipedia articles above (`src/ti.rs`, `regular`, `noun`, `have`): abstract nouns in *-nnät* (`ሓርነት` ħarɨnːɐt; not `ዓይነት`,
whose root ends in n), *-ñña* (`ሓደገኛ`), the plural *-wətti* (`ገዛውቲ`), adjectives *CäCCiC, CäCCaC, CäCCäCti* (`ጸሊም ጸላም ጸለምቲ`), *to have* with its object
(`ኣሎኒ` ʔalːonːi, `ኣለዎ`, `የብሉን`), the heavy object endings after a singular verb (`ነይሩኒ`, `በለትኒ`), *nəssəxa*, *ḥammuštä*, verbs with a weak last or middle
consonant (`ይሰቲ`, `ይመውት`), participles of type B (`ውሱን`).

By hand, with the source of the length:

| | grammar | English Wiktionary | only HornMorpho |
|---|---|---|---|
| nouns, numbers and small words | 11 | 10 | 37 |
| short nouns with possessive endings | 1 (`ወዲ`) | 2 (`ልቢ`, `ሕጊ`) | 5 |
| roots of adjectives | 3 | 5 | 15 |
| verbs with a weak last consonant | 2 | 0 | 10 |

The rules for *while* (`እናበለ`), nouns of manner (`ኣዘራርባ`), mutual nouns (`ዝርርብ`) and infinitives (`ምትሕግጋዝ`) also rest on HornMorpho only. These words and rules stand in
`src/ti.rs` between the lines "HornMorpho only: begin" and "end" and can be deleted there; the ten verb roots are the second list of `FINAL` in `tools/ti_verb_table.py`.
`ን`/`ብ` before an infinitive keeps the infinitive's syllables (`ንምፍላጥ` nɨmɨflatʼ).

Against HornMorpho 5.3.6 (none of its files is included), words for which it has one reading with the same consonants, nouns, adjectives, numbers and other small classes:

| frequent words | words | all lengths right, before | now | long consonants found, before | now | of ours right, now |
|---|---|---|---|---|---|---|
| looked at while the rules were written | 1,574 | 74.8% | 85.5% | 14% | 52% | 96% |
| not looked at, not used for the rules | 1,613 | 73.4% | 80.7% | 14.5% | 40.7% | 93.7% |

The words taken from HornMorpho are part of this score: without them and the rules resting on it alone the two rows are 80.1% and 78.2%. The second row was scored a second time
after words without a source had been taken out.

For verbs (905 words not looked at) 69.3% before and 73.4% now. HornMorpho reads many type A verbs only as type B (`ነበረ` with a long b), against the grammar, so this number has a low ceiling.

## The first version, and the epenthesis fix

The first version (`4f5df10`) was written after an earlier Python prototype, which is not part of this repository, and equalled it byte for byte on 1,727 sentences of running text, all 917 distinct Wiktionary
words, 270,756 generated words and 20,000 random Ethiopic lines. The two error classes below were then fixed in the engine
only, as general rules read off the dev words, so the prototype is no longer the reference for them. Every other language's
output is byte-identical to `origin/main` before and after (33 languages, 3,119 lines each).

Fixed: (1) a carrier after a consonant lost its stop and a sixth-order `እ` took `ɨ` where the gold keeps a coda stop;
(2) `ɨ` placement around `x` and at the end of a word (rule 4 above).

## Evaluation (Wiktionary, kaikki.org extract; CC BY-SA, evaluation only)

`tools/ti_eval.py`. Gold: the entry's IPA where it has one (27 words), else its romanization read into IPA by a fixed table
(a transliteration, so this measures agreement, not pronunciation). Both are scored without length and with the glottal stop.
Split by `md5(word) % 2`; the 27 IPA words are dev whatever their hash, because the rules were tuned on them.

| set | words | PER | word accuracy |
|---|---|---|---|
| dev (`tests/ti_kaikki_dev.tsv`), IPA gold | 27 | 1.3% | 25/27 |
| dev, romanization gold, before the fix | 457 | 2.0% | 414/457 |
| dev, romanization gold, after the fix | 457 | 0.9% | 436/457 |
| **locked test** (`tests/ti_kaikki_test.tsv`, sha256 `98c90f29...`, scored once) | 415 | **2.00%** | 382/415 |

Gate: PER <= 3% on the locked test: passed, scored once, with the first version. That test is spent and was not scored again
after the fix; the fix is measured on dev only (it was fitted there), and no unused pronunciation words exist to cut a fresh test. The test file is romanization gold only, so its PER is agreement with
Wiktionary's transliteration; the real pronunciation error is not measured by any set this size.

Letter table, eval only: every one of the 298 fidel read alone against HornMorpho's `ti_conv_ipa.txt` (Gasser):
`tools/ti_eval.py table`, 0 differ (the table writes the first order `ɛ`/`ə`, the engine `ɐ`; the Wiktionary IPA writes `ɐ`).

Running text: the 1,727 sentences and 20,000 random Ethiopic lines produce no symbol outside the inventory above
and no panic (`tests/ti.rs`, `tests/fuzz_panic.rs`).

## Known misses (dev, not changed)

* Loans and clusters the syllabifier does not get: `ፕሮጀክት` gold `prodʒɐkt`, ours `pɨroʤɐkt`; `ሚኒስትሪ`; `ፊልም`.
* One-off `ɨ` before an affricate or ejective (`ምጅማር`, `ምፍጻም`, `ምቕማጥ`): too few words to make a rule.

## Gutturals and the sixth-order vowel (2026-11-28, `fix/ti-guttural-epenthesis`)

A native rater reported `ዝኽእል` (*who can*) read `zɨxʔɨl`; the correct reading is `zɨxɨʔɨl`.

What the sources say (NOTES in `docs/results/ti-guttural-notes.md`): Tigrinya syllables are CV and CVC; a medial cluster of three
consonants and any word-initial cluster are broken by `ɨ`, a word-final two-consonant cluster takes a final vowel. None of the grammars
read states a rule that `ɨ` is kept before a guttural as such. Wiktionary and the Rayya grammar show the opposite for most
guttural contexts: a consonant plus a guttural makes a cluster (`ንሕና nɨħna`, `ምዕራብ mɨʕrab`, `ሰብዓ sɐbʕa`, `ዘርእና zɐrʔɨna`,
`ቅንዕና kʼɨnʕɨna`, `ምስእዞም mɨsʔɨzom`). A general "gutturals keep `ɨ`" rule was tried (any non-guttural before a bare `ʔ ʕ ħ h`
after `ɨ`): on the old Wiktionary test PER 1.53% -> 1.62% (`ቅንዕና` breaks), so it was rejected under the pre-registered criterion.
The shipped rule is narrower: only the spirantised velars `x xʷ xʼ xʼʷ` (`ኸ ኽ ኾ ቐ`...), which Wikipedia and the Eastern Tigrinya
description give as the allophone of `k kʼ` after a vowel or guttural, so `xʔ` is not a stable coda-onset pair.

Evidence is thin and this is stated plainly: no Wiktionary or grammar word contains `x` followed by a bare guttural (checked on
5,202 Ethiopic strings of the kaikki extract, forms included, plus 608 words of the Rayya grammar), so the rule rests on the rater's
report and on the stem-initial reading (`ኽእል` alone is `xɨʔɨl`, and `ዝ-` is a proclitic). It changes no Wiktionary word.

Measured (`tools/ti_eval.py`, same binary before/after):

| set | before | after |
|---|---|---|
| old locked test (`ti_kaikki_test.tsv`, now dev: looked at twice) | PER 1.53% | PER 1.53% |
| old dev | 0.90% | 0.90% |
| guttural mini-test (`ti_guttural_test.tsv`, 85 words, sha256 `28c45576...`, scored once) | 79/85 words (92.9%), PER 1.37% | 79/85 words, PER 1.37% (identical) |

The mini-test is Wiktionary headword-table forms (`forms[].roman`, not headwords, so disjoint from dev and test) whose letters are
a guttural or a sixth-order consonant next to one. It was cut before the rule was written and not tuned on, but its diff against
the old engine was looked at while exploring (the gold is romanization, so it measures agreement). It contains no `x`+guttural
word, so it checks that the rule does not damage the other guttural contexts; it cannot measure the rule itself.

## 2026-12-22

No letter rule changed. Tigrinya has its own abbreviation list (`src/ti_abbr.tsv`: `ዶ/ር`, `ቤ/ት`, `እ.ኤ.አ.`, `ኪ.ሜ.`); it read them letter by
letter before. `10፡30` is read as a clock time, `5 km` with the unit after the number.

## 2026-12-25: frequent words

- ክልተ, ኣሎ and ሽዱሽተ have their long consonants; ንእሽቶ is `nɨʔɨʃto`.
