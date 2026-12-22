# Meitei, Manipuri (`mni`)

Rule file `data/rules/mni.rules`, Imphal standard, Meetei Mayek script. A letter carries `ə`, also at the end (`ꯑꯃ əmə`);
final consonants have letters of their own (`ꯛ ꯟ ꯡ`), so there is nothing to delete except after `ꯔ` at the end of loans
(`ꯕꯥꯖꯥꯔ badʒaɾ`). `ꯩ ꯧ` are `əj əw`; `ꯏ ꯎ` after a vowel close a diphthong.

Sources: Chelliah 1997, Bhat and Ningomba 1997. Number words: AI4Bharat indic-numtowords (MIT), which agree with Chan's
numeral collection.

| Wiktionary IPA (kaikki.org extract), 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 305 | 38.4% / 91.5% | 18.5% / 2.1% |
| **test** (one look) | 74 | **43.2% / 91.9%** | **19.4% / 2.2%** |

The broad figure is low because most entries write the central vowel as `ɐ`, where the grammars and this file have `ə`; with
`ɐ` written the reading is the same. `lang` (`tools/collapse_mni.py`) merges that sign, the tone accent, the spelling of
glides and long consonants. espeak-ng has no Meitei voice.

Known gaps: the two tones are not in the spelling and are not marked; loans with `ɾ` or `s` closing an inner syllable
(`ꯙꯔꯃ dʱəɾmə`) get an extra `ə`; the Bengali spelling of older print is not covered. Not checked by a native speaker.
