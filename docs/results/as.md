# Assamese (`as`)

Rule file `data/rules/as.rules`, standard of eastern Assam, Bengali-Assamese script. Eight vowels `i u ʊ e o ɛ ɔ a`,
one alveolar series for dentals and retroflexes, `চ ছ` = `s`, `জ য` = `z`, `শ ষ স` = `x` (`s` in clusters).

What the spelling does not show:

* the inherent vowel `ɔ`: dropped at the end after one consonant (`অসম ɔxɔm`), kept after a cluster and in the future
  ending `-িব` (`কৰিব koɹibɔ`), kept inside the word except before number, weekday and classifier second parts;
* vowel harmony: `ɔ ɛ` are `o e` before a syllable with `i` or `u` (`কৰি koɹi`, `কৰে kɔɹɛ`), not across a cluster;
* `C্য` after a vowel is long with an i glide (`অন্য ɔɪnnɔ`), `C্ব` is long (`বিশ্ব bissɔ`).

Sources: Mahanta 2012 (JIPA 42) and 2007 on harmony; Goswami and Tamuli 2003. Number words: AI4Bharat
indic-numtowords (MIT).

| WikiPron `asm_beng_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 2 406 | 76.8% / 90.3% | 6.1% / 2.4% |
| **test** (one look) | 576 | **79.3% / 92.4%** | **5.8% / 2.4%** |
| espeak-ng `as`, test | 576 | 9.9% / 17.7% | 76.3% / 69.5% |

`lang` applies the harmony rule to both sides (`tools/collapse_as.py`): only part of the gold entries write it.

Known gaps: compound boundaries (`বিমানবন্দৰ` should be `bimanbɔndɔɹ`) and loans (`ইছলাম islam`) keep a medial `ɔ` that
speech drops; `ৱ` between vowels varies between `w`, `b` and nothing. Numbers have not been checked by a native speaker.
