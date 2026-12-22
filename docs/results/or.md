# Odia (`or`)

Rule file `data/rules/or.rules`, coastal standard, Odia script. Vowels `i u e o ɔ a` without length; the inherent vowel
is always read, also at the end (`ଭାରତ bʱaɾɔtɔ`), so there is no deletion to guess. `ଯ` = `d͡ʒ`, `ୟ` = `j`, `ଶ ଷ ସ` = `s`,
`ଋ` = `ɾu`, `କ୍ଷ` = `kʰj`, `ଜ୍ଞ` = `ɡj`, `ହ୍ମ` = `mh`; `ଂ` is the nasal of the next stop, else `ŋ`.

Sources: Neukom and Patnaik 2003, Ray 2003; number words from Unicode CLDR (`rbnf/or.xml`).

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
