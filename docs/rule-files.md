# Rule files: a language in one text file

A language whose spelling says most of what is needed lives in `data/rules/<code>.rules`. No Rust, no shared file to
edit: `build.rs` compiles every file of the folder into the crate, and `Lang::parse`, the CLI, the Python package, the
numbers, the letter names and the symbols pick it up. Use a Rust module (`docs/adding-a-language.md`) only when a
language needs a dictionary, word segmentation or a model.

## Work loop

```console
export POLYG2P_RULES=$PWD/data/rules          # files are read at run time: edit, rerun, no build
g2p rules-check eu                            # errors with line numbers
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
`.`), `dotless_i = yes` (I → ı, İ → i), `ties = yes` (keep tie bars in the output), `include = xx` (start from another
file: its rewrites run first, its `[map]` rules lose against this file's, single entries here replace its entries).

**`[classes]`** `V = a e i o u`. Members are separated by spaces and may be longer than one letter; `{FV}` inside a
definition inserts another class.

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
last vowel that fits), or `none`. `-1 / _{C}#` = final syllable when it is closed. `mono = no` leaves words of one
syllable unmarked; `keep = first` keeps the first of several written accents instead of the last. The mark goes right
before the vowel, as espeak writes it. A tone language or one without word stress has `none`.

**`[words]`** `word IPA`: exceptions, with the stress in the IPA. For irregular frequent words only.
**`[clitics]`** words that never get a stress mark.

**`[num]`** number words in ICU's rule-based number format: `BASE: text` or `BASE/RADIX: text`; `<<` the quotient, `>>`
the remainder, `<%set<` `>%set>` `=%set=` by another rule set, `[...]` only when there is a remainder. `%name` on a line
of its own starts a set; the first set is the cardinal. The CLDR data (Unicode licence) has these rules for many
languages (common/rbnf); its arrows `←← →→` are accepted. Write every number word so that `[map]` reads it.

**`[symbols]`** `% = per cent`, also `& + @ ° = $ € £ ¥`. **`[abbrev]`** `dr = doctor` (read when a period follows).
**`[letters]`** names of a to z in IPA (all 26) for acronyms.

## Rules

`LEFT SIDE > RIGHT SIDE / LEFT CONTEXT _ RIGHT CONTEXT | OTHER CONTEXT`, spaces around `>` and `/`.

| | |
|---|---|
| `#` | word boundary (contexts) |
| `{NAME}` | a member of a class; on the right side the member in the same place of that class: `{D} > {T} / _#`, `{V} > {V}ː / _{C}{V}`. `{NAME:2}` picks by the second class of the left side |
| `[abc]` | one of these letters / phones |
| `(ch\|x\|{V})` | one of these sequences |
| `{*}` | anything (one unit) |
| `x?` `x*` `x+` | optional, repeated (contexts) |
| `~x` | not x here; takes no room (contexts): `n > ŋ / _~{V}` |
| `ˈx` `ˌx` `%x` | x with primary / secondary / no stress (`[final]`): `a > ə / _#`, `%{V} > ə` |
| `0` | nothing: `h > 0`, `0 > ə / {C}_{C}#` |
| `\` | the next character as itself |

`>` finds all its matches in the word as it was before the rule. `>>` works from left to right and `<<` from right to
left, each match seeing the changes made so far (harmony, schwa deletion).
