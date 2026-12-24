# Bhojpuri (`bho`)

Rule file `data/rules/bho.rules`, Devanagari. Status: **indicative**. Standard of Bhojpur, Saran and Ballia.

**Score.** Reference: IE-CoR and the English Wiktionary (evaluation only). Words with sha256 % 5 = 0 were kept apart and scored once
(2026-12-22): **91.1%** of 45 words, 1.8% phone errors (without the folds of `tools/collapse_bho.py`: 20.0%). On the other 168 (development
part): 85.1% (82.1% before). Wiktionary's words are partly in Kaithi letters.

* The inherent vowel `ə` is dropped at the end after one consonant or a cluster a syllable can end with, and between
  VC and CV from the right, the same rule as Hindi.
* Long `iː uː eː oː` are short before two consonants (`ओकरा okɾaː`).
* `श ष` = `s`, `ण` = `n`, `क्ष` = `tʃʰ`, `ऐ औ` = `əɪ əʊ`; `इ उ` close a diphthong after a vowel (`गइल ɡəɪl`); `ऽ` keeps and
  lengthens the vowel before it (`कहऽ kəɦəː`).

Checked by reading: the declaration of human rights (91 paragraphs) and 55 Tatoeba sentences. No letter is dropped and every symbol is in the vocabulary.

Sources: en.wikipedia.org Bhojpuri_language (read 2026-12-22): sounds; it calls the stress phonemic, the file can
only set a regular one. The loss and shortening of vowels follow Hindi and are not from a source. Number words:
en.wikipedia.org Bhojpuri_numerals and Y. P. Yadava in E. Chan, "Numeral Systems of the World's Languages". The word
for & is from the UDHR; decimal, minus and the other symbols are the Hindi words of Unicode CLDR.

Not checked by a native speaker; the first things to look at are the shortening of `e o` and the stress.

2026-12-23: the fold reads `nː` as `nn` (`सुनना`). IE-CoR development words (130): 82.3% -> 83.8%, no rule changed. The list has another variety than the file in one point: `ऐ औ` are ɛ ɔ in it (`पैर pɛɾ`, `दौड़ना`), as in Hindi; the file keeps
the diphthongs əɪ əʊ that the published description gives. The infinitives in `-ना` are Hindi citation forms; the list keeps a vowel before `-ना` in some (`काटना`) and not in others (`पीसना`).
