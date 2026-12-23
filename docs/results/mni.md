# Meitei, Manipuri (`mni`)

Rule file `data/rules/mni.rules`, Imphal standard, Meetei Mayek script. A letter carries `ɐ`, also at the end (`ꯑꯃ ɐmɐ`);
final consonants have letters of their own (`ꯛ ꯟ ꯡ`), so there is nothing to delete except after `ꯔ` at the end of loans
(`ꯕꯥꯖꯥꯔ badʒaɾ`). `ꯩ ꯧ` are `ɐj ɐw`; `ꯏ ꯎ` after a vowel close a diphthong.

Sources: en.wikipedia.org Meitei_language and Meitei_script (read 2026-12-22): letter values, the vowel ɐ,
"transcribed as <ə> in recent linguistic work" but "never [ə]" in sound. The place of the stress is not from a
source. Number words: AI4Bharat indic-numtowords (MIT), agreeing with E. Chan, "Numeral Systems of the World's
Languages". Symbols: Unicode CLDR, from its Bengali letters; per cent (`ꯆꯥꯗ`) and rupee (`ꯂꯨꯄꯥ`), both before the number, as in the
text of mni.wikipedia.org. That site also lists native words for 100,000 and up (`ꯂꯤꯆꯥ`, `ꯂꯤꯄꯨꯟ`); its own text mostly has the loans, which are kept.

| Wiktionary IPA (kaikki.org extract), 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 305 | 83.3% / 91.5% | 5.0% / 2.1% |
| dev, older file with `ə` | 305 | 38.4% / 91.5% | 18.5% / 2.1% |
| **test** (one look), older file with `ə` | 74 | **43.2% / 91.9%** | **19.4% / 2.2%** |

`lang` (`tools/collapse_mni.py`) merges `ɐ ə` (both occur in the entries), the tone accent, the spelling of
glides and long consonants. espeak-ng has no Meitei voice.

Known gaps: the two tones are not in the spelling and are not marked; loans with `ɾ` or `s` closing an inner syllable
(`ꯙꯔꯃ dʱɐɾmɐ`) get an extra `ɐ`; the Bengali spelling of older print is not covered; there is no word for the decimal
point, minus and $, for want of a source; `₹500` has the rupee after the number. Not checked by a native speaker.

Scored once at commit 60764af; changed since: the central vowel is written `ɐ`, not `ə` (en.wikipedia.org Meitei_language); words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 38.4% / 91.5% -> 83.3% / 91.5%, so the test number describes the older file. Test not rerun.
