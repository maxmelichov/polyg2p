# Swati (`ss`)

Rule file `data/rules/ss.rules`: Swati, standard orthography. `tf dv` are `tɸ dβ`, `c` the dental click, `hl dl` `ɬ ɮ`, `b` the implosive `ɓ`, `ng` `ŋ`. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

Numbers: the words and the tens from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Swati" (P. C. Taljaard); lishumi
nakubili 12, emashumi lamabili nakune 24, imfica 9, tinkhulungwane letintsatfu 3000, sigidzi, tigidzi 10⁶ as in the FLORES-200 sentences.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
The dictionary has no implosive (`b bh` are `b`) and writes `ch` as `ǀɦ`; `lang` folds these.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 12,053 words | 67.8% / 97.7% | 4.4% / 0.5% |
| test, 2,947 words, scored once 2026-12-22 | 68.0% / 98.0% | 4.3% / 0.4% |

espeak-ng has no voice.

## Known gaps

* The plain `k` and `t` vary between ejective and weakly voiced.
* Breathy voice of `d g j` is not written.
* English names inside a sentence are read with the letters of the language.
