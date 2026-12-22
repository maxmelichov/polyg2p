# Sanskrit (`sa`)

Rule file `data/rules/sa.rules`, Devanagari, the Classical pronunciation as taught today with Vedic spelling accepted.
`a` is `ɐ`, `ā` `ɑː`; `e o` are long, `ai au` are `ɑj ɑw`; `ś ṣ s` = `ɕ ʂ s`; visarga is `h`. Every letter is read. The
Vedic accent marks `॑ ॒` are accepted and not read; `ळ` is `ɭ`. Anusvara is the nasal of the next stop, `m` at the end
and a nasal vowel before sibilants, `h`, `r`. A long affricate is written with its closure (`गच्छति ɡɐttɕʰɐti`).

Stress is the weight rule of the textbooks (the last heavy syllable among the second, third and fourth from the end);
the gold does not mark it.

Sources: en.wikipedia.org Sanskrit (read 2026-12-22): sounds, anusvara, the Classical stress rule; W. D. Whitney,
"Sanskrit Grammar", chapter VI (Wikisource, public domain): §478b for the compounds with -adhika-. Number words:
AI4Bharat indic-numtowords (MIT) for 0 to 99. Symbols: Unicode CLDR; decimal and minus are the Sanskrit words that
CLDR has for Hindi.

| WikiPron `san_deva_broad`, 2026-12-22 | n | word acc | PER |
|---|---|---|---|
| dev | 7 819 | 99.8% | 0.0% |
| **test** (one look) | 1 977 | **99.7%** | **0.1%** |

The list comes from a transcription module that follows the spelling, so the score says that the letters are read right.
espeak-ng has no Sanskrit voice.

Not modelled: the echo vowel after a final visarga (`-aḥ` as `ɐhɐ`), sandhi across words, the Vedic pitch accent, and the
schwa dropping of modern Hindi speakers.

Scored once at commit d6098ba; changed since: words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 99.8% -> 99.8%. Test not rerun.
