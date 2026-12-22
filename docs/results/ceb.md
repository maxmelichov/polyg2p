# Cebuano (`ceb`, also `bisaya`)

Rules in `data/rules/ceb.rules`, Cebu City standard. The spelling is phonemic apart from the stress and the glottal stop. The
glottal stop is written before a first vowel, between vowels and for a hyphen before a vowel (`tan-aw` tanʔaw). Accents of careful
texts are read: `á` stress, `â` stress and final `ʔ`, `à` final `ʔ`. Without accents the stress is on a closed penult, on the last
syllable of loans in `-yon`, `-l`, `-r`, else on the penult.

Stress and final glottal stops of 1,760 frequent words come from J. U. Wolff, *A Dictionary of Cebuano Visayan* (1972; "copyright is
claimed until 1982, thereafter ... in the public domain"; Project Gutenberg 40074). Numbers are the native ones (`kaluhaan ug usa`).

Sources: Wikipedia "Cebuano language"; Wolff's dictionary, introduction sections 3 and 4.

## Scores

`tools/eval_rules.py ceb`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ceb.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ceb_latn_broad | dev (3108) | polyg2p | 87.4% / 2.7% | 88.9% / 2.4% |
| ceb_latn_broad | test (787) | polyg2p | 85.6% / 3.2% | 87.0% / 2.9% |

## Known gaps

* Stress is not scored: the gold has none. Words outside the table are guessed (in Wolff's word forms 44% of the open penults
  leave the stress to the last syllable).
* Final `ʔ` of words outside the table is not written; most remaining phone errors are this.
* Spanish and English names (`j`, `ia`, `ao`) are read by simple rules; amounts are read with native numbers, Spanish ones are also used.
