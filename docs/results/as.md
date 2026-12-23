# Assamese (`as`)

Rule file `data/rules/as.rules`, standard of eastern Assam, Bengali-Assamese script. Eight vowels `i u ʊ e o ɛ ɔ a`,
one alveolar series for dentals and retroflexes, `চ ছ` = `s`, `জ য` = `z`, `শ ষ স` = `x` (`s` in clusters).

What the spelling does not show:

* the inherent vowel `ɔ`: dropped at the end after one consonant (`অসম ɔxɔm`), kept after a cluster and in the future
  ending `-িব` (`কৰিব koɹibɔ`), kept inside the word except before number, weekday and classifier second
  parts, the plural endings `-বোৰ -বিলাক -সমূহ -সকল` with or without a case ending (`দেশসমূহত dɛxxomuɦɔt`) and `-কৈ` (`আটাইতকৈ ataɪtkoɪ`);
* the case endings `ৰ ত ক লৈ ৰে` straight after digits belong to the number (`২০১০ৰ` = `দুই হাজাৰ দহৰ`)
* vowel harmony: `ɔ ɛ` are `o e` before a syllable with `i` or `u` (`কৰি koɹi`, `কৰে kɔɹɛ`), not across a cluster;
* `C্য` after a vowel is long with an i glide (`অন্য ɔɪnnɔ`), `C্ব` is long (`বিশ্ব bissɔ`).

Plural endings and `আটাইতকৈ`: en.wiktionary.org (-সমূহ, -সকল, -বিলাক are suffixes put after a whole word; read 2026-12-23).
Sources: en.wikipedia.org Assamese_language (read 2026-12-22): letter values, vowel harmony, the loss of the final ɔ.
What it does not give (conjuncts with ব and য, the values of য়, the stress) is general knowledge, checked only on
the dev part of the gold. Number words: AI4Bharat indic-numtowords (MIT). Symbols: Unicode CLDR; টকা and ঋণাত্মক as
in Tatoeba sentences, দশমিক as in CLDR Bengali.

| WikiPron `asm_beng_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 2 406 | 76.8% / 90.3% | 6.1% / 2.4% |
| **test** (one look) | 576 | **79.3% / 92.4%** | **5.8% / 2.4%** |
| espeak-ng `as`, test | 576 | 9.9% / 17.7% | 76.3% / 69.5% |

`lang` applies the harmony rule to both sides (`tools/collapse_as.py`): only part of the gold entries write it.

Known gaps: compound boundaries (`বিমানবন্দৰ` should be `bimanbɔndɔɹ`) and loans (`ইছলাম islam`) keep a medial `ɔ` that
speech drops; `ৱ` between vowels varies between `w`, `b` and nothing. Numbers have not been checked by a native speaker.

Scored once at commit 27e0e0e; changed since: the letter names and abbreviations are gone; words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 90.3% -> 90.3%. Test not rerun.
