# Middle Low German (`gml`)

Rule file `data/rules/gml.rules`. The written language of the Hanse (Lübeck, 14th and 15th century). Vowels in open syllables are long, final
b d g are p t x, `g` is [ɣ] ([j] before i), `sch` [sk], `d` between vowels [ð], `v` [f] at the start and [v] inside words, unstressed e [ə].
Letter values: English Wikipedia "Middle Low German" (after A. Lasch, 1914); number words from general knowledge; checked against the dev part of gml_latn_broad and
wikt_gml.

## Accuracy

Gold: WikiPron `gml_latn_broad` and Wiktionary `wikt_gml`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on), 2026-12-23 | 117 | 64.1% | 12.1% | 86.3% | 3.7% |
| test (scored once) | 26 | 53.8% | 15.6% | 76.9% | 4.8% |

The vowel of a stem after `ge- be-` (`gewesen` ɣəwˈɛːzən) and v for u before a consonant (`vnde`, `vp`) were added after the test, and the umlaut stems
(`schone`, `over`, `grone`, `vogen`, `luden`), named below but until 2026-12-23 hidden behind the rule for open syllables, are read: dev 82.1% / 5.0% -> 86.3% / 3.7%
(gml_latn_broad). The test line is from before.

## Known gaps

* Umlaut of o and u is not written in the texts; it is read in a few stems only (`schone`, `grone`, `over`).
* The vowels lengthened in open syllables are given as [ɛː ɔː aː]; many reconstructions have diphthongs.
* Marked `status = indicative`: the gold is small and its vowel notation changes from word to word.
