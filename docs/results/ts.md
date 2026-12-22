# Tsonga (`ts`)

Rule file `data/rules/ts.rules`: Tsonga, South African orthography. `x` is `ʃ`, `c` `tʃʼ`, `sw` the whistled `ʂ`, `v` `β`, `vh` `v`, `dl tl hl` `dɮ tɬʼ ɬ`, breathy `mh nh rh gh` `mʱ nʱ rʱ ɡʱ`. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
The dictionary has one affricate for `ts` and `c` and writes `dz` as `dʐ`; `lang` folds both, so `ts`/`c` confusions do not count.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 11,944 words | 84.0% / 97.7% | 3.0% / 0.4% |
| test, 3,056 words, scored once 2026-12-22 | 84.7% / 98.3% | 2.8% / 0.3% |

espeak-ng has no voice.

## Known gaps

* `b` at the start of some words is implosive in the dictionary; it stays `b`.
* English names inside a sentence are read with the letters of the language.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
