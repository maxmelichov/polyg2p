# Venda (`ve`)

Rule file `data/rules/ve.rules`: Venda, standard orthography. the dentals `ṱ ḓ ṋ ḽ` are `t̪ʼ d̪ n̪ l̪`, `fh vh` `ɸ β`, `tsh dzh` `tʃʰ dʒ`, the plain stops are ejective. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
The dictionary labels the alveolar `d` as `dʒ` and `dzh` as `dzɦ` to keep them apart from the dentals; `lang` folds `d dʒ dzɦ`, so a confusion among these does not count.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 11,943 words | 80.7% / 99.5% | 3.0% / 0.1% |
| test, 3,057 words, scored once 2026-12-22 | 79.9% / 99.6% | 3.1% / 0.1% |

espeak-ng has no voice.

## Known gaps

* A labialised `bw pw` is said with a velar (`bɡw`) by some speakers.
* English names inside a sentence are read with the letters of the language.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
