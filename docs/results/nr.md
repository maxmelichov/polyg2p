# Southern Ndebele (`nr`)

Rule file `data/rules/nr.rules`: isiNdebele of South Africa, standard orthography. `rh` is `x`, `kg` `kx`, `tj tjh` `tʃʼ tʃʰ`, `c q` the clicks `ǀ ǃ`, `hl dl` `ɬ ɮ`, `b` the implosive `ɓ`, the long vowel of `iin- een-` is written `ː`. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

Numbers: 1 to 200, 1000 and 2000 from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Southern Ndebele" (P. B.
Skhosana); the forms after a noun (asithandathu 6, alikhomba 7, alithoba 9, amatjhumi amabili nasithandathu 26, iinkulungwana ezimatjhumi
amabili 20,000) as in the Southern Ndebele Wikipedia, page "Ukubala ngesiNdebele" and others, where Chan has athandathu, akhomba, athoba.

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

* Numbers above 200 are built with the agreements of the smaller ones; not checked by a native speaker.
* The dictionary has an ejective `kʼ` in some stems (`ikareko`); all plain `k` are written `k`.
* A University of Pretoria thesis on the two Ndebele languages (chapter 3) agrees with the letter table; it also has `mf mv` as ɱ + affricate, `kgh` aspirated and an
  r-sound in `nd nt` for most speakers, which are not written.
* Breathy voice of `d g j` is not written.
* English names inside a sentence are read with the letters of the language.
