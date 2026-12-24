# Maltese (`mt`)

Rule file `data/rules/mt.rules`, standard Maltese. Letter values written from general knowledge, no source opened; checked against the
dev part of mlt_latn_broad. Number words from CLDR
(Unicode licence), with the units
of 21 to 99 in their independent form (`sitta u ħamsin`) and `u` only before the last part (`elf disa' mija u erbgħa u tmenin`).

`għ` and `h` are silent: they lengthen a neighbouring vowel, make a glide between vowels and are `ħ` at the end of a word;
`għi` is `ɛj`, `għu` is `ɔw`. The gold also lists pharyngealised (`aˤː`) and old (`ɣ`) variants of the same words; we write the
plain ones. Obstruents agree in voice with the last one of the cluster and are voiceless at the end of a word, across the
hyphen of the article too (`it-tbatija`).

Before a unit the number has its form before a noun and the noun is singular from 11 on, except after 102 to 110: `mitt metru`, `tliet mitt
metru`, `ħames kilometri`, `ħdax-il kilometru`, `mija u ħames kilometri` (R. Fabri, "The syntax of numerals in Maltese", 1994, table 3; "Grammatical
agreement in Maltese", ex. 8). So also before `elf` and `miljun` (`tliet mitt elf`). `-il` has no stress. Before a written noun the number keeps its independent form (`108 dixxijiet`).

The ending `-għu` is `aw` (`jistgħu`, `setgħu`), in the stem `għu` is `ɔw`. Both are current (Wikipedia "Maltese language", Phonology;
Wiktionary "jistgħu" lists both); that the ending has one and the stem the other is our choice, no source states it. `għi` is `ɛj`
everywhere (`erbgħin` ɛrbɛjn, the first form in Wiktionary; ɛrbajn is current too).

Vowel length and stress are not written. They are predicted from the shape of the word (final `-iC -uC` long and stressed,
closed final syllables stressed, open penults of `a i o u` long, the Italian endings `-iku -iċi -logu -grafu` stressed on the third
syllable from the end). The gold has length but no stress marks, so the stress itself is not measured.

| WikiPron `mlt_latn_broad`, 2026-12-22 | n | word acc | PER |
|---|---|---|---|
| dev | 12,658 | 91.7% | 1.4% |
| **test** (one look) | 3,179 | **91.3%** | **1.6%** |
| espeak-ng `mt` on test | 3,179 | 3.1% | 48.2% |

There is no fold for transcriber differences, both scores of `eval_rules.py` are the same.

Known gaps: length in Italian loans and in `-aC` finals (about two thirds of the errors), `z` as `d͡z` outside `-izza-`, English and
Italian names.

## 2026-12-23

- The ending -għu has no stress: `jistgħu jˈɪstaw`, `jaqtgħu jˈaʔtaw` (Wiktionary /ˈjɪs.taw/).
- Checked against the Academy's "Tagħrif fuq il-Kitba Maltija", revised (Akkademja tal-Malti, in Maltese), rules 35 to 37,
  https://akkademjatalmalti.org/wp-content/uploads/2015/05/taghrif_rivedut1.pdf : `għi` is said ei or ai, `għu` ou or eu, and the Academy says so
  of the ending too (`belgħu`, `tiegħu`, `semgħu`), where we write `aw`; a long `u` before `h ħ għ q` is said uo. No rule was changed: the gold has
  `aw`, and six rules for long `-aC` finals did not raise the development score.
