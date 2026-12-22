# Sylheti (`syl`)

Rule file `data/rules/syl.rules`, Syloti Nagri script, the speech of Sylhet.

* No aspirated stops: the lost breath is a high tone on the vowel after the consonant (`ꠈꠣꠟꠤ xa˥li`, `ꠗꠣꠘ da˥n`).
* `ꠇ` is `k` next to `i u` and `x` elsewhere; `ꠙ ꠚ` are `ɸ`; `ꠌ ꠍ` `s`; `ꠎ ꠏ` `z`.
* The inherent vowel `ɔ` is dropped at the end after one consonant and between VC and CV, kept after a cluster.

Sources: Gope and Mahanta 2014, 2016; SOAS Working Papers in Linguistics 18 (2017). Number words: Omniglot for 0 to 50,
the tens and up; **51 to 99 are the Bengali words in Sylheti sounds**, not from a Sylheti source.

| WikiPron `syl_sylo_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 311 | 59.2% / 85.9% | 18.0% / 3.9% |
| **test** (one look) | 72 | **65.3% / 84.7%** | **17.3% / 5.4%** |

`lang` (`tools/collapse_syl.py`) merges the sign of the high tone (acute or tone letter), `ɸ f`, `ʊ u`, `ɪ i`, `ɦ h` and
the length sign. espeak-ng has no Sylheti voice.

Scored once at commit 7e33b06; changed since: spelling of 11 to 13 and 15 to 18 in `[num]` (`bˈaɾɔɔ` is now `bˈaɾɔ`), after
Omniglot's own romanisation (`baro`, `tero`, one final vowel); dev unchanged, test not rerun.

Known gaps: the tone of words that lost an initial `h` and of aspirates at the end of a word (`ꠝꠥꠈ muk`) is not marked; compounds
and some frequent words keep a vowel that the rule drops (`ꠢꠇꠟꠦ ɦɔxɔle`); text in Bengali letters is not covered. Not
checked by a native speaker.
