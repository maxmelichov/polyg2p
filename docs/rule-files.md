# Rule files: a language in one text file

A language whose spelling says most of what is needed lives in `data/rules/<code>.rules`. No Rust, no shared file to
edit: `build.rs` compiles every file of the folder into the crate, and `Lang::parse`, the CLI, the Python package, the
numbers, the letter names and the symbols pick it up. Use a Rust module (`docs/adding-a-language.md`) only when a
language needs a dictionary, word segmentation or a model.

## Work loop

```console
export POLYG2P_RULES=$PWD/data/rules          # files are read at run time: edit, rerun, no build
g2p rules-check eu                            # errors with line numbers, notes on numbers
g2p rules-trace eu etxea ibaina               # every step of a word
echo "Kaixo, 25 etxe." | g2p eu
uv run tools/eval_rules.py eu --pairs 25 --show 40 --espeak eu
```

`eval_rules.py` splits the gold by hash and shows the dev part only; `--split test` gives the one final number.

## Sections

`//` starts a comment (at the start of a line or after a space). Order of a word: `[words]`, else `[pre]` → `[map]` →
`[post]` → `[stress]` → `[final]`.

**Header** (`key = value` before the first section): `name`, `alias` (space separated codes: ISO 639-3 and others),
`script` (ISO 15924; Latin words in a text of another script go to the English engine), `gold` (WikiPron files for the
evaluation), `decimal` (word for the decimal separator), `minus`, `thousands = ,` (when 1,000 is a thousand; default
`.`; set by `tools/number_separators.py`, see `docs/number-separators.md`), `dotless_i = yes` (I → ı, İ → i), `typed = 1:ӏ |:ӏ` (characters people
type for a letter: replaced next to a letter when no digit is beside them, before numbers are read, but a digit not beside one capital alone: А1. к1э is кӏэ, `21-рэ`
keeps its number), `apostrophe = ʻ` (every kind of apostrophe or quote mark next to a letter, `' ’ ʼ ꞌ ʻ ‘`, is this letter, except the marks around a
quotation: `‘` with a `’` at the end of a later word or after a full stop, two equal marks when all of them pair up. `ʼ always`: also in such a
pair. A file whose `[map]` gives an apostrophe a sound has `apostrophe = ʼ` without saying so, and a sign it does not list is read like the one it
lists), `spelling_of = az` (a second script of a
language the package reads, in Rust or by a rule file: only `[pre]` is needed, it writes the word in the other
language's spelling, and that language reads the whole text with its numbers, stress and symbols), `reader = fa` (a variety whose script leaves vowels out: the reading model of that language, `fa.g2p` with `fa-read.tsv`, writes the text in its sounded
spelling, `<code>-read.tsv` gives the words of the variety, sounded spelling and new spelling or plain word and new spelling, and the rules of this file read the result), `numbers = es` (the numbers for which
`[num]` has no words, all of them without a `[num]`, are read in that language, each as a whole and in its own sounds: with words up to 20, 21 is
*veintiuno*; without the header a number above the last word is read digit by digit, and one without any word is silent. A number has no word
when no line reaches it, when its line is empty or `=%none=`, and when the line would leave out a part, as `20: twenty` does for 21. A
decimal number is lent as a whole when the file has no word for the sign or for one of the numbers around it. So is a number with a minus sign,
`%` or a unit (km, kg, °C) that has no word here and one there. What that language has no word for either is read by the one that its own
file names, and no further: `numbers = en-au` in `tpi.rules` serves all files that name Tok Pisin. A number whose words are also those of a larger
one (`thousand ten one` for 10,001 and 11,000) is lent too, and the larger one keeps the words. From the square of the largest unit on (a thousand thousands) a number has no word. English, Mandarin and Japanese
numbers need the data files of those languages), `english = en-gb` (texts that mix the language's own spelling with English spelling,
word by word: a word of the English dictionary is read in that English, `en` or an accent code, and `[english]` writes it in the sounds of
the language; see below), `jamo = yes` (Hangul syllables are split into letters), `ties = yes` (keep tie bars in the output), `include = xx` (start from another
file: its rewrites run first, its `[map]` rules lose against this file's, single entries here replace its entries; the other file may have an
`include` itself). A word in another script is read by the file when its rules cover all its letters, else by that
script's language. A text that is wholly in the second alphabet of a language is read by the file of that alphabet when there is one (`tt` with Latin letters:
`tt-latn`, `kk` with Arabic ones: `kk-arab`), unless all its letters are also those of Arabic and none of its words is in the header `shown_by = ساي تيدق` of that file; a line of plain ASCII letters in a language of another alphabet is English.

**`[classes]`** `V = a e i o u`. Members are separated by spaces and may be longer than one letter; `{FV}` inside a
definition inserts another class.

**`[text]`** rewrites of the raw text, before anything else reads it (words, numbers, punctuation, brackets). Capitals
are still there; `{letter}`, `{digit}`, `{space}` match one such character, `#` is the start or end of the text:
`: > ː / {letter}_{letter}`, `\{ {letter}+ \} > 0` (cuneiform determinatives), `{D} > {SUB} / {letter}_~{digit}`.
Subscript digits after a letter (h₂) are part of the word in every rule-file language.

**`[pre]`** rewrites of the spelling, one after the other, each over the whole word: `ph > f`.

**`[map]`** spelling to phones. At each letter the longest left side that fits wins; of two as long, one with a context;
then the first in the file. Letters no rule covers are dropped (`rules-trace` lists them as `unmapped`).
`c > s / _[ei]`, `qu > k`, `h > 0` (silent), `á > ˈa` (a written accent sets the stress).

**`[post]`** rewrites of the phones before the stress is placed; **`[final]`** after it. A phone is a letter with its
diacritics, modifier letters and length mark: `t` does not match `tʲ`, `a` does not match `aː`. Two letters under a tie
bar are one phone: write affricates as `t͡ʃ`, and non-syllabic vowels as `i̯` (the mark is dropped in the output, but
the letter does not count as a syllable).

**`[stress]`** The lines are tried in order, the first that fits wins: `PLACE [PHONES] [/ LEFT_RIGHT]`. PLACE is
`initial`, `penult`, `antepenult`, `final`, a number (2 = second syllable, -2 = penult), `first` / `last` (the first /
last vowel that fits), or `none` (with a context or a pattern: no stress in a word that has a vowel it fits). `-1 / _{C}#` = final syllable when it is closed. `mono = no` leaves words of one
syllable unmarked; `keep = first` keeps the first of several written accents instead of the last. The mark goes right
before the vowel, as espeak writes it. A tone language or one without word stress has `none`.

**`[english]`** (with `english = ` in the header) rewrites of the phones of an English word, one after the other: `θ > t`, `e ɪ > e`. They
are those of `g2p en-gb` with ʧ ʤ ʦ ʣ as one letter each and the stress before the vowel; a diphthong is two phones. An unstressed ə
comes as the vowel letters it is written with, in capitals, and with an r that is not said: *about* `A`, *nation* `I O`, *doctor* `O R`; so
`A > a`, `(E R|A R) > a`. A final *-le* gives `L E` (*table*). One no rule names is ə, as is one without a letter (*rhythm*).
ɜː has the first letter of its spelling behind it, *church* `ɜː U`, *first* `ɜː I`; the rule for ɜː takes both: `ɜː [OU] > ɔ`. Nothing else of the file is used on these words, but
with `[stress]` `none` the stress is taken away. Which words: those the dictionary `en.lex` has, in the letters a to z, of two letters and more,
that are not in `[words]` or `[clitics]`: list there the words of the language that look like an English one (pcm `don`, `wan`, `make`).
A word the dictionary does not have is never guessed, it is read by `[map]`, and so are all words when `en.lex` is not there. Use it only when a count over
real texts shows that most dictionary words in them are English: in Bislama or Krio they are words of the language (`we`, `save`, `mas`).

**`[words]`** `word IPA`: exceptions, with the stress in the IPA. For irregular frequent words only. `word = spelling` reads the word by
the rules as if it were spelled so (is `rafsígaretta = rafsíkaretta`); letters of the file's own (`κ`, `·`) may stand in the spelling.
**`[accents]`** words with the accents, final glottal stops and hyphens that ordinary spelling leaves out (ceb `bátà walâ`), separated by
spaces: a word written without them is read as the entry, its other letters stay. Header: `accents = o:u e:i` (letters that count as the same
in the look-up), `accents_prefix = mag gi`, `accents_suffix = ng` (put before or after a word of the list; the word keeps its accents, a
suffix takes the place of the final glottal stop).
**`[clitics]`** words that never get a stress mark.

**`[unmarked]`** `kakou > kākou`: words that people type without their macrons, glottal stops or tone marks. The header names those
characters, `marks = āēīōūʻ`. The whole text given to one call decides: where one of them stands anywhere, in small letters or
capitals, the author writes them, and a word without them is meant so; in a text without any of them the words of the section are
read as marked. A single word is a text too: alone, it is unmarked. Groups with a space between them, `āēīōū ʻ`, count each for itself: a text with ʻ and
without macrons gets the macrons only (Tongan and Hawaiian are often typed so). `tools/polynesian_marks.py` writes the section for Fijian and the
Polynesian languages. The line is a plain word, not a pattern, and other rules see the marked word.

**`lexicon = nb`**, **`lexicon = th`** (header): the word list of another language reads what this file does not list in `[words]` or
`[clitics]`. `nb`: the Bokmål list and letter model read the word, except where a pattern of **`[own]`** fits it: one pattern a line, as the left side and context of a
rule (`gj`, `g / _[eiy]`, `ja / _#`). Without their data files the rules read every word. `th`: the Thai word list cuts a run of letters into words
and gives those of several syllables in regular spelling, syllable by syllable, which the rules of this file read with their own sounds and tones.

**`[num]`** number words in ICU's rule-based number format: `BASE: text` or `BASE/RADIX: text`; `<<` the quotient, `>>`
the remainder, `<%set<` `>%set>` `=%set=` by another rule set, `[...]` only when there is a remainder. `%name` on a line
of its own starts a set; the first set is the cardinal. The CLDR data (Unicode licence) has these rules for many
languages (common/rbnf); its arrows `←← →→` are accepted. A set named `%ordinal` reads a number joined to a word by a
hyphen (ky `19-кылым`, not `5-ке`), sets named `%º` and `%ª` a number with that sign (gl `9.º posto`, `15ª vez`; a bare º only up to ten, `30º` is a temperature). Write every number word so that `[map]` reads it.
A file with number words also reads Roman numerals from II to XXXIX (`século XVIII`), capitals of two letters and more.

**`[symbols]`** `% = per cent`, also `& + @ ° = $ € £ ¥`. **`[abbrev]`** `dr = doctor` (read when a period follows).
**`[units]`** `km = kilometre, kilometres` (read directly after a number: the form after 1, then the form after any other
number; one form if the noun does not change; with a third form the second is for 2 to 10 and 102 to 110, the third for the rest. A set
`%counted` in `[num]` has the number words that stand before a unit: mt `mitt metru`, but `mija` alone), also `km/h`, `°C`, `m²`; `tools/cldr_units.py` writes the section from the Unicode CLDR. Header keys: `unit_first = yes` when the unit is said
before the number, `range` = the word between the numbers of `5–10 km`, `times` = the word for `×`.
**`[letters]`** names of a to z in IPA (all 26) for acronyms. A capital one-letter word that is in `[words]` or
`[clitics]` is read as the word.

## Rules

`LEFT SIDE > RIGHT SIDE / LEFT CONTEXT _ RIGHT CONTEXT | OTHER CONTEXT`, spaces around `>` and `/`.

| | |
|---|---|
| `#` | word boundary (contexts) |
| `{NAME}` | a member of a class; on the right side the member in the same place of that class: `{D} > {T} / _#`, `{V} > {V}ː / _{C}{V}`. `{NAME:2}` picks by the second class of the left side |
| `[abc]` | one of these letters / phones |
| `(ch\|x\|{V})` | one of these sequences. In a context each may be any pattern: `(#\|{C}r)_([kg]\|s#)`; on the left side only plain sequences and whole classes |
| `{*}` | anything (one unit) |
| `x?` `x*` `x+` | optional, repeated (contexts) |
| `~x` | not x here; takes no room (contexts): `n > ŋ / _~{V}` |
| `ˈx` `ˌx` `%x` | x with primary / secondary / no stress (`[final]`): `a > ə / _#`, `%{V} > ə` |
| `0` | nothing: `h > 0`, `0 > ə / {C}_{C}#` |
| `r > R` | a capital that `[pre]` writes is a sign of the file's own (here a silent r) which later rules can name; every other capital on a left side is read as the small letter, as words are |
| `\` | the next character as itself |

`x+` and `x*` may also stand on the left side. Left sides are lower-cased, as the words are (not in `[text]`).

`>` finds all its matches in the word as it was before the rule. `>>` works from left to right and `<<` from right to
left, each match seeing the changes made so far (harmony, schwa deletion).

## Scripts that leave vowels out

Persian, Urdu and Pashto do not write short vowels. For such a language the rule file reads a *sounded spelling*, one letter for one sound,
and `src/reader.rs` writes it: `<code>.g2p` in the data folder is a character tagger over the sentence (`tools/train_reader.py`; the
strings of its classes are set by `tools/reader_names.py`), `<code>-read.tsv` (word, tab, sounded spelling) an optional list of words
with one reading. Both are found by name; no Rust is needed for a new language. Number words, symbols and `[clitics]` are written in the
sounded spelling. Marks of the author win over the model. See `data/rules/fa.rules`, `data/rules/ur.rules`, `data/rules/ps.rules` (which has
the stress in the sounded spelling as well).
