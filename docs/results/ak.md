# Akan (`ak`)

Rule file `data/rules/ak.rules`: Asante and Akuapem Twi in the unified orthography. `ky gy hy` are `t͡ɕ d͡ʑ ɕ`, `tw dw hw` the same with rounding, `i u a` are nasal after a nasal consonant, a nasal before a consonant is a syllable.

## Accuracy

Gold: the English Wiktionary's Akan entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 21 words | 0.0% / 61.9% | 60.2% / 16.9% |
| test, 4 words, scored once 2026-12-22 | 0.0% / 50.0% | 43.8% / 12.5% |

Far too few words to say anything (`status = indicative`); all rows mark tone and mix Asante, Akuapem and Fante. `lang` drops tone.

espeak-ng has no voice for the language.

## Known gaps

* Tone is not in the spelling and is not written.
* `e` and `o` stand for two vowels each ([e ɪ], [o ʊ]); `e o` are written.
* Numbers: the Akan list of J. Essegbey in "Numeral Systems of the World's Languages" (Chan, Numeralbank copy), with `ne` between the parts, checked against
  the Akan number module of Wiktionary and the Asante list of UniNum (Ritchie et al. 2019), from which `ɔpepepem` 10⁹
  comes; not checked by a native speaker.
