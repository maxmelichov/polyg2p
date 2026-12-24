# Samoan (`sm`)

Rules in `data/rules/sm.rules`, the formal register (t, n, ŋ; the colloquial one has k and ŋ). The spelling with the glottal stop and
macrons is phonemic; `l` is a tap between a, o, u and i. Stress on a long last vowel or a last diphthong, else on the penult.

Sources: Wikipedia "Samoan language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), and UniNum (Ritchie et al. 2019, CC BY 4.0) (million, billion).

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py sm`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_sm.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_sm | dev (14) | polyg2p | 85.7% / 2.9% | 85.7% / 2.9% |
| wikt_sm | test (4) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Words typed without marks

235 frequent words are read with the glottal stop and the macron when they are typed without (`faapea`, `latou` lātou), from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0) (`tools/polynesian_marks.py`). Any other
word typed without marks has the glottal stop between two equal vowels (`faasamoa` faʻasamoa); in those dictionaries 124 of 135 such places have it. Test: the headwords of the English
Wiktionary, marks taken away, share read as with them: 66.7% before, 74.2% after (384 words, the part the list was checked on), 63.5% before, 73.0% after (159 words, unseen part). No running
text with marks was at hand; in the Universal Declaration of Human Rights, typed plain, 308 of 2,840 words change.
The list is used only for marks that the text given in one call does not have (`[unmarked]` in the rule file), macron and glottal stop each for itself; a single word is read as unmarked.

## Known gaps

* In texts without glottal stop and macron words outside the list lose both; `o`, `ua`, `lou`, `iai`, `toe`, `ta` have two readings and stay plain. `vaalele` and `itiiti` get a
  glottal stop that they do not have.
