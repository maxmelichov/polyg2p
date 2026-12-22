# Dogri (`doi`)

Rule file `data/rules/doi.rules`, Jammu standard, Devanagari. Status: **unmeasured**: no public pronunciation list, no
espeak-ng voice.

* Tones are written as in our Punjabi: a tone letter right after the vowel. `घ झ ढ ध भ` at the beginning of a word are
  `k tʃ ʈ t p` with a low tone (`घर kə˩ɾ`), elsewhere `ɡ dʒ ɖ d b` with a high tone on the vowel before (`दुद्ध dʊ˥dd`).
* `ह` after a vowel, `ह्` and the apostrophe are a high tone (`बीह् biː˥`, `पं'जी pə˥ndʒiː`); `ह` after an initial consonant
  is a low tone (`ज्हार dʒaː˩ɾ`).
* The inherent vowel `ə` is dropped as in Hindi; `ऐ औ` = `ɛː ɔː`.

The tones of the numerals agree with U. S. Bahri's transcriptions (in E. Chan, "Numeral Systems of the World's
Languages"): `trí`, `bíí` high, `jàr` low.

Sources: Gupta's and Ghai's grammars, Wikipedia on the tones and their spelling. Number words: AI4Bharat
indic-numtowords (MIT).

Known gaps: `घ झ ढ ध भ` before a stressed vowel in the middle of a word have a low tone after them in speech, the file
always writes the high tone before them. Not checked by a native speaker.
