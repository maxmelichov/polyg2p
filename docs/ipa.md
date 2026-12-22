# The IPA inventory

A phoneme vocabulary that does not depend on the language: every symbol of the International Phonetic Alphabet, a
grammar that puts symbols together into segments, and the code to read, clean and fold such strings.

| File | What |
|---|---|
| `data/ipa/symbols.tsv` | 807 atomic symbols, one Unicode character each, with stable ids. Compiled into the crate (95 KB) |
| `data/ipa/lookalikes.tsv` | characters that are often typed instead of a symbol (`g` U+0067, Greek `ε`, Cyrillic `а`). Compiled in (4 KB) |
| `data/ipa/segments.tsv` | 33,843 segments written out by the grammar, with class and articulation. Reference only, not compiled in |
| `src/ipa.rs` | tokenizer, normaliser, segment parser, ids, folding to the espeak vocabulary |
| `src/bin/ipa.rs` | the same on the command line |
| `tools/ipa_symbols.py` | writes `symbols.tsv` (`--check` compares) |
| `tools/ipa_coverage.py` | measures the grammar on published inventories, which it downloads |

## What "every language" means here

* **Living and extinct languages with a published description**: measured below. All segments of PHOIBLE 2.0 parse,
  and all phones of the WikiPron files (544 files, 348 language codes), which include Gothic, Akkadian, Egyptian, Coptic, Old and Middle Chinese, Old
  English, Old Norse, Old Irish, Ancient Greek, Syriac and Old East Slavic, except for the broken strings listed below.
  Transcriptions of 1,663 language codes in the English Wiktionary were read as running text.
* **Reconstructed languages**: BDPROTO (268 inventories, 229 languages, most of them reconstructed) and its Ancient Near East set parse
  except for 11 strings that are not single sounds. Sounds of unknown value have no IPA letter by definition; they are
  written with cover symbols and indices (`H`, `h₁ h₂ h₃`), which are in the set.
* **Languages nobody described** cannot be checked, by anyone. The claim for them is weaker: the set is
  compositional. Place, manner, phonation, airstream, secondary articulation, length and tone each have their own
  signs, so a sound that can be described in articulatory terms has a spelling, attested or not. A sound outside that
  description system would not.
* **Sign languages** have no spoken segments and are outside the IPA.

## Symbols

Columns: `id`, `symbol`, `codepoint`, `name` (Unicode), `type`, `description`, `status`, `canonical`, `in_espeak_vocab`,
`espeak`, `note`.

| status | symbols | |
|---|---|---|
| current | 295 | the IPA chart: consonants, vowels, diacritics, suprasegmentals, both tone notations, and the raised form of every letter |
| extIPA | 68 | extensions for disordered speech (2015 chart with the 2024 changes), also used for rare sounds of ordinary languages |
| VoQS | 23 | voice quality symbols (2016 chart) |
| obsolete | 143 | withdrawn from the IPA but still found in sources: `ʦ ʧ ʨ`, `ɩ ɷ`, `ʇ ʗ ʖ`, `ƥ ƭ ƙ`, `ɼ`, palatal and retroflex hooks |
| non-IPA | 278 | national and field traditions (`ɿ ʅ ʮ ʯ`, `ȶ ȡ ȵ ȴ`, `ᴀ ᴇ`, `ƛ`, the jers `ь ъ`), espeak-ng's `ᵻ`, cover symbols, tone digits, punctuation |

588 of the 807 are canonical, that is, `normalize` leaves them alone; 239 are in the usual espeak vocabulary.

**Ids** are stable: an id is never changed or reused, new symbols go to the end. 0 is padding, 1 an unknown character,
2 and 3 begin and end. A model for any language takes the whole range; after `normalize` only canonical ids occur.

## Segments

`ipa::parse` reads one phone. The grammar:

```
segment = [ꜛ|ꜜ] part { [tie] part } [tone]      all consonants, or all vowels and glides; at most 5 parts
part    = { raised letter | displaced mark } letter { combining mark } { raised letter | ʼ | ˞ | length | index | (mark) }
tone    = tone letters | tone digits | ꜛ | ꜜ, with a phonation mark or ˀ
```

The result has a class (consonant, vowel, diphthong, triphthong, affricate, prenasalized, doubly articulated, click,
contour, tone, or modifier for a lone feature) and a description built from the parts: `kʷʼ` is a "labialized
voiceless velar ejective plosive". Strings are refused when they contain an unknown character, a mark without a
letter, two marks that exclude each other (voiced and voiceless), or consonants and vowels without a tie bar.

`segments.tsv` is the output of `ipa segments`: letters times the marks that make sense on them (homorganic affricates
and prenasalized stops, two closures, clicks with their accompaniments, vowels with up to two or three marks, falling
and rising diphthongs, tone contours of up to three points). The rules are articulatory. No list of attested segments
was read to make it, and it does not say which language has which segment. The grammar is open, the list is not: it
leaves out tone marks (any vowel or sonorant takes any tone) and stacks of three or more rare marks.

## Coverage

`tools/ipa_coverage.py`, 2026-12-22. Distinct strings are split by a hash into dev (80%) and test (20%), and the
grammar was adjusted on dev. Three things keep test from being a clean held-out set. A count of the characters of all of PHOIBLE, and
its `X|Y` entries, were looked at before the split. The six inventories were scored on test before the last change
to the tokenizer (marks in parentheses, tied raised letters), which came from dev strings of Wiktionary. The first test run of the
WikiPron phones read unrelated files in the same folder and was thrown away; the row shows the second run.

| Source | dev n | dev parsed | dev in list | test n | test parsed | test in list |
|---|---|---|---|---|---|---|
| PHOIBLE 2.0 phonemes | 2,546 | 2,546 (100.00%) | 75.6% | 657 | 657 (100.00%) | 74.4% |
| UPSID, the part in PHOIBLE | 730 | 730 (100.00%) | 85.5% | 189 | 189 (100.00%) | 78.8% |
| PHOIBLE allophones | 2,580 | 2,554 (98.99%) | 68.9% | 647 | 640 (98.92%) | 69.7% |
| CLTS / BIPA sounds | 7,023 | 7,023 (100.00%) | 64.6% | 1,742 | 1,742 (100.00%) | 64.7% |
| PanPhon segments | 4,617 | 4,617 (100.00%) | 75.9% | 1,120 | 1,120 (100.00%) | 75.3% |
| BDPROTO + Ancient Near East | 539 | 530 (98.33%) | 87.8% | 127 | 125 (98.43%) | 90.5% |
| WikiPron phones | 2,873 | 2,842 (98.92%) | 65.4% | 731 | 723 (98.91%) | 62.6% |
| WikiPron pronunciations | 3,454,919 | 3,454,898 (99.999%) | - | 861,881 | 861,877 (99.9995%) | - |
| Wiktionary transcriptions | 812,747 | 812,487 (99.97%) | - | 203,144 | 203,090 (99.97%) | - |
| Index Diachronica | 1,588 | 1,573 (99.06%) | - | 446 | 440 (98.65%) | - |
| espeak-ng phoneme strings | 242 | 242 (100.00%) | - | 55 | 55 (100.00%) | - |

* The first seven rows are single sounds, the last four running transcriptions. *parsed* for a sound: read as one segment, tone or
  feature; for a transcription: no unknown character and no mark without a letter, which is a weaker test. *in list*: also spelled out in `segments.tsv` (tie bars, order of
  marks and tone apart).
* PHOIBLE writes `n̪|n` when its source does not say whether a sound is dental or alveolar; both readings must parse.
* The parse itself was checked against the sources' own labels on dev: consonant, vowel or tone agrees with PHOIBLE's
  class for all 2,446 strings without `|`; nasal, lateral, trill and tap agree for all 1,480 simple segments, length for
  98.6% (the other 34 are half-long, which PHOIBLE counts as long), ejective for 2,385 of 2,397 (`ʼ` on a sonorant, `mʼ`, is
  described as glottalized here). Against the names of CLTS, manner agrees for
  97%, place for 94%, vowel height for 97%. The differences looked at are conventions: PHOIBLE calls `h` "spread glottis", CLTS
  puts `ǃ` with the alveolars.

### What does not parse

Every string left over in the inventories, dev and test together:

* **PHOIBLE phonemes, UPSID, CLTS, PanPhon**: none.
* **PHOIBLE allophones** (33 strings of 3,227): a consonant with a vowel given as one allophone (`d̪ʉ`, `ʔe`, `ɣue`, `aʔa`,
  `əɹ`), loanword marks (`<o>`), a mark in front of its letter (`̩ʃ`, `̯i̯`), a tone followed by `ʔ`.
* **BDPROTO** (11 of 666): syllables listed as segments (`ri ru re ro ræ rɑ riu`), an optional glide (`(w)æ`, `(w)ɑ`),
  Americanist `y` for palatalisation (`dy`, `ly`).
* **WikiPron phones** (23 of 3,604): phones that WikiPron cut in the wrong place (`d͡ː`, `t͡ː`, `ː͡s`, `ː͡ʂ`, `ː͡ʐ`, `d̥͡t͡`, `t͡ʼ`, `t͡ʲ`, `t͡ˤ`),
  marks that contradict each other (`n̩̯`, `ŭː`), a stray `ˇl`, and characters that are not IPA (Burmese and Chinese letters, a zero-width
  space, a full-width comma). 16 more are punctuation or link marks, not phones (`‿ * ) ~ ’ ( , –` and similar).

In running transcriptions the rest is of the same kind: 25 of 4.3 million WikiPron pronunciations and 314 of 1.0 million Wiktionary
transcriptions keep a mark with no letter in front of it (`(k̚)ˀ` in Tibetan, `.́ɪ`), the Slovene circumflex below
(`o̭`), or a letter of another script. Of the 1,663 language codes with a Wiktionary transcription in dev, 1,622 have none.
Index Diachronica leaves 21 of 2,034 strings, bare feature marks inside sound-change rules and placeholders (`$ @ Ω`).

### Sources

Evaluation only; none of their lists is in the repository.

| Source | Licence |
|---|---|
| PHOIBLE 2.0 (Moran and McCloy 2019), includes UPSID | CC BY-SA 3.0 |
| CLTS / BIPA sounds | CC BY 4.0 |
| PanPhon `ipa_all.csv` | MIT |
| BDPROTO, with its Ancient Near East inventories | CC BY-SA 4.0 |
| WikiPron | Wiktionary data, CC BY-SA |
| English Wiktionary, transcriptions of 1,745 language codes (kaikki.org extract) | CC BY-SA 4.0 |
| Index Diachronica | CC BY-NC-SA 3.0; read only |
| espeak-ng phoneme sources | GPL-3.0; read only |

The symbols, descriptions and foldings were written for this project from the published IPA, extIPA and VoQS charts; the character
names are Unicode's.

## Using it

```rust
use polyg2p::ipa;
ipa::normalize("t'a:");                    // tʼaː
ipa::tokenize("ˈt͡ʃʰãːⁿda˥");               // ˈ  t͡ʃʰ  ãː  ⁿd  a  ˥   with kinds
ipa::unknown_symbols("aω");                // [('ω', Some("ʊ"))]
ipa::parse("ŋ̊ǃʰ")?.describe();
ipa::encode("ʧa");                         // ids of t͡ʃa
ipa::to_espeak_vocab("ᶑa᷄");                // ɗ̠ā́
```

```python
from polyg2p import ipa_symbols, ipa_tokenize, ipa_normalize, ipa_to_espeak_vocab, ipa_unknown, ipa_parse, ipa_encode, ipa_decode
```

`normalize` reads typewriter signs by context. `'` after a voiceless consonant is an ejective, before a syllable it is stress;
`:` after a letter is length unless a space or the end of a sentence follows; `!` and `?` directly before a letter are a click and a
glottal stop; `¹`-`⁵` after a syllable are Chao pitch levels, before a word they are left alone (word accents). Running text with
quotation marks can defeat these rules: strip the punctuation first. `λ`, `ł`, `ω` and others that mean different sounds
in different traditions are not replaced, only reported with a suggestion.

`to_espeak_vocab` writes any IPA string inside the usual espeak vocabulary, for models trained on espeak phonemes.
It keeps contrasts where the vocabulary has a sign for them: affricates become `ʧ ʤ ʦ ʣ`, contour tones are split into
level marks, `ᶑ` is `ɗ̠`. It loses extIPA detail (weak articulation, denasalisation, lip offset), and raised letters
become full letters: `ⁿd` and `nd` are the same afterwards. The output of this crate survives
`normalize` followed by `to_espeak_vocab` unchanged, checked in `tests/ipa.rs` on a few sentences per language. Japanese needs its
dictionary pack and is checked on five written-out strings only. For the languages of `data/rules` the test runs the spellings of the
file and asks only that every symbol is in the inventory. One inconsistency showed up there: the Arabic varieties
write ASCII `g` where the other languages write `ɡ`.

## Limits

* Philological notations are not IPA. In `ḱ`, `ṣ`, `c` (for [ts]) or `y` (for [j]) every character is known, but the reading
  depends on the tradition. Map them to IPA first.
* Letters without a tie bar are separate for `tokenize`. `tʃ` in running text can be a cluster, so it stays two segments;
  `parse` reads it as an affricate because there the caller says that it is one phone.
* A raised letter between two letters is attached by rule (nasals and stops go to the following obstruent after a vowel,
  `ʰ` goes to a consonant after a vowel). A tie bar or a syllable dot removes the doubt.
* The order of raised letters is kept (`kʼʷ` and `kʷʼ` stay different strings).
* Two descriptions are wrong, the parse is not: a voiceless lateral release with `ʼ` (`kʟ̝̥ʼ`) should say ejective, not
  glottalized, and `ʼ` in front of a sonorant (`ʼm`) should say preglottalized, not ejective.
* Descriptions name the letters as the chart does. What a source means by a letter (`a` as a central vowel, `r` as any
  rhotic) is not in the string.
