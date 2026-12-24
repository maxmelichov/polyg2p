# Sylheti (`syl`)

Rule file `data/rules/syl.rules`, Syloti Nagri script, the speech of Sylhet.

* No aspirated stops: the lost breath is a high tone on the vowel after the consonant (`ꠈꠣꠟꠤ xa˥li`, `ꠗꠣꠘ da˥n`).
* `ꠇ` is `k` next to `i u` and `x` elsewhere; `ꠙ ꠚ` are `ɸ`; `ꠌ ꠍ` `s`; `ꠎ ꠏ` `z`.
* The inherent vowel `ɔ` is dropped at the end after one consonant and between VC and CV, kept after a cluster.

Sources: en.wikipedia.org Sylheti_language (read 2026-12-22): sounds, the lost aspirates and their high tone. It also
reports a newer analysis with three tones (low after an old initial aspirate), which is not used here. The loss of
the inherent vowel is checked only on the dev part of the gold. Number words: the Sylheti list of
UniNum (Ritchie et al. 2019, CC BY 4.0), put into Sylheti letters, compared with Wikivoyage, Sylheti phrasebook, and Wiktionary; decimal,
minus and most symbols are the Bengali words of Unicode CLDR in Sylheti letters, not from a Sylheti source.

| WikiPron `syl_sylo_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 311 | 59.2% / 85.9% | 18.0% / 3.9% |
| **test** (one look) | 72 | **65.3% / 84.7%** | **17.3% / 5.4%** |

`lang` (`tools/collapse_syl.py`) merges the sign of the high tone (acute or tone letter), `ɸ f`, `ʊ u`, `ɪ i`, `ɦ h` and
the length sign. espeak-ng has no Sylheti voice.

Scored once at commit 7e33b06; changed since: spelling of 11 to 13 and 15 to 18 in `[num]` (`bˈaɾɔɔ` is now `bˈaɾɔ`), with
one final vowel (`baro`, `tero`); the hundred is a word of its own (200 `dˈui ʃˈɔ`); minus and the symbols now follow CLDR Bengali letter by letter, 0 to 99 the Sylheti list of UniNum. Dev 85.9% -> 85.9%, test not rerun.

Known gaps: the tone of words that lost an initial `h` and of aspirates at the end of a word (`ꠝꠥꠈ muk`) is not marked, unless a quote mark stands for the `h` (`‘ꠀꠔ` a˥t "hand"); compounds
and some frequent words keep a vowel that the rule drops (`ꠢꠇꠟꠦ ɦɔxɔle`). Text in Bengali letters, the usual script
today (https://bn.wikipedia.org/wiki/সিলেটি_ভাষা), is read through Syloti Nagri; স is ʃ and s is written ছ; the sign ্য and ক্ষ have no rule of their own. Not
checked by a native speaker.
