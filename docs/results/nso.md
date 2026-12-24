# Northern Sotho (`nso`)

Rule file `data/rules/nso.rules`: Northern Sotho, Sepedi standard orthography. `g` is `ɣ`, `b` `β`, `d` before i and u the retroflex `ɭ`, `kg` `kx`, the plain stops are ejective, nasals before a consonant are syllabic. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

Numbers: 0 to 100, 1000 and 10⁶ from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy); dikete tše, dimilione
tše as in the FLORES-200 sentences (UniNum has dikete lesome without tše); compounds above 100 by the same pattern.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
Syllabic nasals are the broad errors.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 11,999 words | 80.8% / 99.3% | 2.7% / 0.1% |
| test, 3,001 words, scored once 2026-12-22 | 81.5% / 98.9% | 2.6% / 0.1% |

espeak-ng has no voice.

## Known gaps

* `e o` stand for three vowels each; one value is written.
* English names inside a sentence are read with the letters of the language.

## 2026-12-23: foreign names

A doubled consonant is one (`Philippines`, `Massif`), except `ll mm nn rr`, which Sepedi has itself (a syllabic consonant and a plain one); the consonant table of
Wikipedia "Northern Sotho" has no long consonants. An acronym joined by a hyphen is spelled: `US-China`, `Super-G`.

## 2026-12-23: sources in the language itself

`e o` are closed (`e o`, not `ɛ ɔ`) before a syllable with `i u` and before final `-ng`: Modiba, thesis in Sepedi, University of Limpopo 2024, 5.2.2.3, after Chokoe 2021. Not scored
again: the word list was not at hand. `R50` is diranta, km² dikilomitara sekwere (Department of Basic Education,
mathematics glossary). No Sepedi source was found for `d` before `i u`.
