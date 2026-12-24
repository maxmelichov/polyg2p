# Odia (`or`)

Rule file `data/rules/or.rules`, coastal standard, Odia script. Vowels `i u e o ɔ a` without length; the inherent vowel
is always read, also at the end (`ଭାରତ bʱaɾɔtɔ`), so there is no deletion to guess. `ଯ` = `d͡ʒ`, `ୟ` = `j`, `ଶ ଷ ସ` = `s`,
`ଋ` = `ɾu`, `କ୍ଷ` = `kʰj`, `ଜ୍ଞ` = `ɡj`, `ହ୍ମ` = `mh`; `ଂ` is the nasal of the next stop, else `ŋ`.

Sources: en.wikipedia.org Odia_language (read 2026-12-22): phonemes, the final ɔ, nasals before stops. What it does
not give (the stress, ଋ, single conjuncts) is general knowledge, checked only on the dev part of the gold. Decimal,
minus and symbols: Unicode CLDR. Numbers: Unicode CLDR; between 24 and 99 the forms of the Wiktionary number module and
of UniNum (Ritchie et al. 2019) where both and the spoken list of the South Asian Numeral Database (SAND) differ from it
(ଅଣଚାଳିଶ 39, ଏକସ୍ତରି 71, ଅନେଶତ 99).

| Wiktionary IPA (kaikki.org extract), 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 1 596 | 95.4% / 98.7% | 1.4% / 0.4% |
| **test** (one look) | 418 | **94.5% / 98.6%** | **1.5% / 0.5%** |
| espeak-ng `or`, test | 418 | 50.0% / 50.2% | 26.8% / 26.6% |

There is no WikiPron list for Odia. The Wiktionary transcriptions follow the letters closely (probably generated), so
the score says that the letters are read right, not that connected speech is. `tools/collapse_or.py` accepts the
spelled-out clusters (`ks`, `dʒn`, `hm`) for the spoken ones.

Known gaps: loanwords drop some inherent vowels that the file reads (`ବାଲତି balti`, `ଫୋନ pʰon`); numbers and stress
(initial) have not been checked by a native speaker.

Scored once at commit 2605993; changed since: the letter names and abbreviations are gone; words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 98.7% -> 98.7%. Test not rerun.

## 2026-12-23

- ବ written under ଶ ସ ତ ଧ ନ ଜ … is w, the letter ୱ of the newer spelling (`ସ୍ବାଧୀନ swˈadʱinɔ`, `ବିଶ୍ବ bˈiswɔ`; en.wikipedia.org Odia_script); under ମ and ର it is b (`କିମ୍ବା`, `ପୂର୍ବ`).
