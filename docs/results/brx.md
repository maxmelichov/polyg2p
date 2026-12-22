# Bodo (`brx`)

Rule file `data/rules/brx.rules`, standard of Kokrajhar, Devanagari.

**Score.** Reference: the Bodo lists of Peiros and Starostin and of the Linguistic Survey of India (both CC BY 4.0, github.com/lexibank)
with Wiktionary's spelling (evaluation only), joined by meaning (`tools/concept_gold.py`), so a few pairs are different words. Only 17
words, too few to keep some apart: all were seen while the rules were checked. 11 of the 17 are read as the reference has them after the
folds of `tools/collapse_brx.py`.

The letters have values of their own: `अ` and the inherent vowel are `ɔ`, `ओ` is `ɯ`, `ऐ` `ɯi`, `औ` `ɯu`, `ं` `ŋ`, `ज` `z`. The
inherent vowel is dropped at the end and in VC_CV, unless an apostrophe follows (`बर' bɔɾɔ`). `य व` after a vowel close a
diphthong (`मोनथाय mɯntʰai`).

Checked by reading: the readings of 1 to 30, the tens, 100 and 1000 agree phone by phone with the Boro transcriptions in
E. Chan's "Numeral Systems of the World's Languages" (tones aside); article 1 of the declaration of human rights agrees
with its romanisation on Omniglot.

Sources: en.wikipedia.org Boro_language_(India) (read 2026-12-22): sounds, plain unreleased stops at the end of a
syllable. The letter values come from comparing the number words of AI4Bharat indic-numtowords (MIT) with the
transcriptions of A. Brahma and S. R. Sharma in E. Chan, "Numeral Systems of the World's Languages". The loss of the
inherent vowel and the stress are not from a source. Symbols: Unicode CLDR.

Known gaps: the two tones are not written in the spelling and are not marked. Not checked by a native speaker; there
is no word for the decimal point, minus and %, for want of a source.
