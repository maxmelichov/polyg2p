# Tswana (`tn`)

Rule file `data/rules/tn.rules`: Tswana, standard orthography (`š` or `sh`). `g kg` are `x kx`, the plain stops are ejective, a nasal before a consonant and the final `ng` are syllabic. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

Numbers: the numerals, tens and hundreds as in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Tswana", and UniNum,
Google's table of number names (Ritchie et al. 2019, Numeralbank copy); lesome le bongwe 11, masome a mabedi le bone 24, dikete tse tharo
3000 as in the FLORES-200 sentences (the two lists count some nngwe).

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
Syllabic nasals and `n` for `ŋ` before a velar account for almost all of the broad errors.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 11,973 words | 64.0% / 98.8% | 5.0% / 0.2% |
| test, 3,027 words, scored once 2026-12-22 | 65.9% / 98.8% | 4.7% / 0.2% |

On the same test words espeak-ng (voice `tn`) has 1.4% / 1.6% and PER 51.3% / 54.5%; most of that is notation (`ʊ ɪ β χ`,
no ejectives). With those folded for both, a sample of 1,497 dev words gives espeak 17.2% and PER 22.4%: it reads `tl` as `ɬ` or `K`, a final
`ng` as `ŋɡ` and a final `e` as `l`.

An independent check: 86 of 87 Tswana words of the English Wiktionary (development part, letters and phrases left out) agree once
vowel height ([ɪ ʊ] against our `ɛ ɔ`), tone, ejection, aspiration and the place of `kg` are folded.

## Known gaps

* `e o` stand for three vowels each (`ɪ e ɛ`, `ʊ o ɔ`); one value is written, as in the dictionary.
* English names inside a sentence are read with the letters of the language.

## 2026-12-23: sources in the language itself

In words of two syllables `e o` are closed before a last `i u` (`pedi`): SADiLaR African Language Grammar Portal, "Vowels". Not scored
again: the word list was not at hand. `R50` is diranta, km² sekwere sa dikilometara (Department of Basic Education, mathematics glossary).
