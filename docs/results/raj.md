# Rajasthani (`raj`)

Rule file `data/rules/raj.rules`, Devanagari. Marwari-based written language (alias `mwr`).

**Score.** Reference: Wiktionary's transcriptions of Marwari (evaluation only) and the ASJP list (CC BY 4.0; no length, tone or aspiration)
with Wiktionary's spelling, joined by meaning (`tools/concept_gold.py`), so some pairs are different words or forms. Only 12 words, too few
to keep some apart: all were seen while the rules were checked. 11 of the 12 are read as the reference has them after the folds of
`tools/collapse_raj.py`.

* The inherent vowel `ə` is dropped at the end after one consonant or a cluster a syllable can end with, and between
  VC and CV from the right, the same rule as Hindi.
* `ळ` = `ɭ`, `ण` = `ɳ`, `श ष` = `s`, `ऐ औ` = `ɛː ɔː`.
* Left out because the spelling does not show them: the implosives of Marwari and the high tone left by a lost `h`.

Checked by reading: a few sentences written for the purpose; no public text was used. No letter is dropped and every symbol is in the vocabulary.

Sources: en.wikipedia.org Marwari_language (read 2026-12-22): sounds. The loss of vowels follows Hindi; that and the
stress are not from a source. Number words: omniglot.com (0 to 20, tens, 100 and up) and the Mewari, Malvi and
Harauti lists in E. Chan, "Numeral Systems of the World's Languages"; 21 to 99 are checked against the Marwari lists of
UniNum (Ritchie et al. 2019) and of the South Asian Numeral Database (SAND), which give 29, 39, 49, 83 and 89. Decimal,
minus
and the symbols are the Hindi words of Unicode CLDR.

Not checked by a native speaker; the first things to look at are the numbers between 21 and 99, the implosives and the tones.
