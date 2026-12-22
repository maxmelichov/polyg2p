# Southern Sotho (`st`)

Rule file `data/rules/st.rules`: Southern Sotho, South African orthography; the Lesotho spelling (`li`, `oa`, `kh` for `kg`) is not covered. `kg` is `kx`, `hl` `ɬ`, `q` `ǃ`, the plain stops are ejective, nasals before a consonant and the first of `ll` are syllabic. Stress is on the penult, words of one syllable carry none. Tone is not in the
spelling and is not written.

## Accuracy

Reference: the NCHLT-inlang pronunciation dictionary (CTexT / SADiLaR, https://hdl.handle.net/20.500.12185/365, CC BY 3.0), 15,000
words. Its pronunciations come from letter-to-sound rules that practitioners of the language checked, so it is evidence for the letters,
not for exceptions, and a high score is expected of any correct rule set. Split by `sha256(word) % 5`.
Syllabic nasals and `l̩` and the spelling of `qh` (`ǃɦ` there, `ǃʰ` here) are the broad errors.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 12,013 words | 61.0% / 99.0% | 5.9% / 0.1% |
| test, 2,987 words, scored once 2026-12-22 | 60.6% / 99.2% | 6.0% / 0.1% |

espeak-ng has no voice.

## Known gaps

* `e o` stand for three vowels each; one value is written.
* `v` in loans is often said as `f`; it stays `v`.
* English names inside a sentence are read with the letters of the language.
* The number words come from Wiktionary's numeral entries where it has them and from general knowledge elsewhere, the compounds
  too; no grammar was opened. They need a native speaker's check.
