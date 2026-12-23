# Cebuano (`ceb`, also `bisaya`)

Rules in `data/rules/ceb.rules`, Cebu City standard. The spelling is phonemic apart from the stress and the glottal stop. The
glottal stop is written before a first vowel, between vowels and for a hyphen before a vowel (`tan-aw` tanʔaw). Accents of careful
texts are read: `á` stress, `â` stress and final `ʔ`, `à` final `ʔ`. Without accents the stress is on a closed penult, on the last
syllable of loans in `-yon`, `-l`, `-r`, else on the penult.

Stress and final glottal stops of 1,760 frequent words come from J. U. Wolff, *A Dictionary of Cebuano Visayan* (1972; "copyright is
claimed until 1982, thereafter ... in the public domain"; Project Gutenberg 40074). Numbers are native to ten and Spanish-derived above it
(`baynte uno`, `mil nuybe siyentos setentay otso`), as is common for counts over ten, years, money and large numbers.
`ng` before `l` is ŋ (`kinahanglan`), before `r` and in a few Spanish words ŋɡ.

A grave accent before a consonant is stress (`lumàd`), a macron a long stressed vowel (`malā`).

Sources: KWF, "Giya sa Ortograpiyang Sinugbuánong Binisayâ" (2022, https://kwfwikaatkultura.ph/wp-content/uploads/2024/03/Sebwano.pdf: accents, abbreviations); Wikipedia "Cebuano language", "Cebuano numerals"; Wolff's dictionary, introduction sections 3 and 4.

## Scores

`tools/eval_rules.py ceb`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ceb.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ceb_latn_broad | dev (3108) | polyg2p | 87.5% / 2.6% | 89.1% / 2.4% |
| ceb_latn_broad | test (787) | polyg2p | 85.6% / 3.2% | 87.0% / 2.9% |

## Known gaps

* Stress is not scored: the gold has none. Words outside the table are guessed (in Wolff's word forms 44% of the open penults
  leave the stress to the last syllable).
* Final `ʔ` of words outside the table is not written; most remaining phone errors are this.
* Spanish and English names (`j`, `ia`, `ao`) are read by simple rules; native numbers above ten (`kaluhaan ug usa`) are
  also used, and in `ika-20` they are the rule; digits are read with the Spanish ones there too.
* From a million on, the count of millions is native and the rest Spanish-derived (`usa ka milyon singko`).
