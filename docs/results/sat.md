# Santali (`sat`)

Rule file `data/rules/sat.rules`, Ol Chiki script, northern standard. Ol Chiki is an alphabet, so every sound is written:
`ᱜ ᱫ ᱵ ᱡ` are `ɡ d b ɟ` before a vowel and the checked stops `kʼ tʼ pʼ cʼ` at the end, before a hyphen and before a
voiceless consonant (`ᱢᱤᱫ mitʼ`), unless `ᱽ` keeps them voiced; `ᱷ` aspirates; `ᱹ` makes `ᱟ ᱮ` into `ə ɛ`; `ᱸ ᱺ` nasalise.

Sources: en.wikipedia.org Santali_language and Ol_Chiki_script (read 2026-12-22): letter values, checked final stops,
stress on the second syllable (loans, which the spelling does not mark, may differ). Number words: AI4Bharat
indic-numtowords (MIT); thousand and lakh as in E. Chan, "Numeral Systems of the World's Languages". Symbols: Unicode
CLDR; ᱟᱨ as in Wiktionary and Tatoeba.

| Wiktionary IPA (kaikki.org extract), 2026-12-22 | n | word acc | PER |
|---|---|---|---|
| dev | 367 | 89.1% | 4.5% |
| **test** (one look) | 88 | **92.0%** | **2.6%** |

No notation is folded beyond the evaluator's own. espeak-ng has no Santali voice. Text in Bengali, Odia, Devanagari or
Latin letters is not covered. Known gaps: `ᱦ` between vowels, a glottal stop for some speakers; the stress (second
syllable) is not measured; per cent is `ᱥᱟᱭᱠᱚᱲᱟ`, after the number, as in sat.wikipedia.org; there is no word for the decimal point
and minus, for want of a source; not checked by a native speaker.

Scored once at commit cef7047; changed since: words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 89.1% -> 89.1%. Test not rerun.
