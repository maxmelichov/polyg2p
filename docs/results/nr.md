# Southern Ndebele (`nr`)

Rule file `data/rules/nr.rules`: isiNdebele of South Africa, standard orthography. `rh` is `x`, `kg` `kx`, `tj tjh` `tʃʼ tʃʰ`, `c q` the clicks `ǀ ǃ`, `hl dl` `ɬ ɮ`, `b` the implosive `ɓ`, the long vowel of `iin- een-` is written `ː`. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
The dictionary writes the long vowel of `iin- een-` once, without a mark; `lang` drops the length.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 11,943 words | 89.7% / 98.2% | 1.2% / 0.2% |
| test, 3,057 words, scored once 2026-12-22 | 89.9% / 98.1% | 1.2% / 0.2% |

espeak-ng has no voice.

## Known gaps

* The dictionary has an ejective `kʼ` in some stems (`ikareko`); all plain `k` are written `k`.
* Breathy voice of `d g j` is not written.
* English names inside a sentence are read with the letters of the language.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
