# Tongan (`to`)

Rules in `data/rules/to.rules`. The spelling with fakauʻa and toloi is phonemic. Every vowel is a syllable. The stress is on a long last
vowel, else on the penult; an acute on the last vowel (the definitive accent, `falé`) moves it. Numbers are the full forms
(`uofulu mā taha`), not the digit-by-digit reading.

Sources: Wikipedia "Tongan language"; Wiktionary, number list for Tongan.

## Scores

There is no collapse file; `lang` equals `broad`. The gold is small (37 test words).

`tools/eval_rules.py to`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_to.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ton_latn_broad | dev (137) | polyg2p | 99.3% / 0.1% | 99.3% / 0.1% |
| ton_latn_broad | test (37) | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

## Words typed without marks

About 300 frequent words are read with fakauʻa and toloi when they are typed without (`oku` ʻoku), and with the long vowels when only
the macron is missing (`maʻolunga` māʻolunga): 513 lines, from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0) and Unicode CLDR (`tools/polynesian_marks.py`). Two equal vowels stay as they are, `ngaahi` is written so. Test: the
Universal Declaration of Human Rights, which has fakauʻa but no macrons, fakauʻa taken away, length and stress not compared: 65.7% before, 69.8% after (2,127 words, the part the
list was checked on), 73.5% before, 91.8% after (770 words, unseen part). The gold without its marks: 69.9% before, 80.5% after (123 words), 72.5% before, 78.4% after (51 words, unseen).

The list is used only for marks that the text given in one call does not have (`[unmarked]` in the rule file); fakauʻa and toloi count each for itself, because Tongan is often typed with fakauʻa
and without macrons, as the Declaration is: there `tauʻataina`, `ngaue`, `mamani` get their long vowels, and `oku` stays as it is. Marked text (25 paragraphs of the Tongan Wikipedia, 1,593 words) reads exactly as
without the list; before, 5 words of it changed. The same paragraphs typed plain: 62.6% without the list, 66.0% with it (1,019 words, two thirds of the vocabulary), 76.3% and 86.3% (358 words, the other third).
A fully marked line that happens to have a fakauʻa and no macron can still get a wrong one (`mahina`, `pehe`).

A word of a word list is a text of one word. Nothing tells whether its writer uses the marks, so it is read as unmarked, as people type: `alu`, `mahina`, `oku`, `pehe` of the gold are read ʻalu, māhina, ʻoku,
pehē: development part 99.3% without the list, 96.4% with it, and 99.3% for the same words in a line that has both marks.

## Known gaps

* In texts without marks words outside the list lose them.
* The definitive accent is only read when it is written; the shift before enclitics (`fale ni`) is not made.
* `b` is read p (loans).
