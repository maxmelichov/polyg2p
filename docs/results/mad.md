# Madurese (`mad`)

Rules in `data/rules/mad.rules`, the 2008 spelling and older texts without `â`. `a` and `e` are ɤ and ɨ after voiced and aspirated consonants and
after l r s y w that follow a high vowel. `bh dh ḍh jh gh` are voiceless aspirated stops.

**Score.** Reference: Wiktionary's transcriptions (evaluation only), the ASJP list (CC BY 4.0; no length, tone or aspiration) and ABVD (CC
BY 4.0) with Wiktionary's spelling, joined by meaning (`tools/concept_gold.py`), so some pairs are different words or forms. Only 15 words,
too few to keep some apart: all were seen while the rules were checked. 13 of the 15 are read as the reference has them after the folds of
`tools/collapse_mad.py`.

Sources: Wikipedia "Madurese language"; Omniglot, numbers in Madurese.

## Scores

## Known gaps

* No source for the stress was at hand; it is put on the penult.
* Loans from Indonesian do not always raise the vowel.
