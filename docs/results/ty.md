# Tahitian (`ty`)

Rules in `data/rules/ty.rules`, for the spelling of the Tahitian Academy. `f`, `v` are ɸ, β after o and u, `h` is ʃ between i and o, u.
Stress: the last long vowel or diphthong (`tāpōnē`, `paraoa`, `fārerei`), else the penult; `-raʼa` does not move it; a last vowel that
repeats the one before the glottal stop does not count (`ariʼi`).

Sources: Direction de la culture et du patrimoine, "L'accent" (service-public.pf/dcp, in French; stress); Wikipedia "Tahitian language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), Wiktionary, Wikivoyage (Tahitian phrasebook), Tahitian Wikipedia
(years such as `piti tauatini e hōʼē`). No open source for a word for a million was found: from 1,000,000 on the digits are read.

## Scores

Indicative only: a handful of Wiktionary entries, too few for a score. There is no collapse file.

`tools/eval_rules.py ty`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ty.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_ty | dev (7) | polyg2p | 85.7% / 4.2% | 85.7% / 4.2% |
| wikt_ty | test (3) | polyg2p | 66.7% / 7.1% | 66.7% / 7.1% |

## Words typed without marks

152 frequent words are read with ʼeta and tārava when they are typed without (`aita` ʼaita, `raau` rāʼau), from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0) and four grammatical words (`tools/polynesian_marks.py`).
Any other word typed without marks has the glottal stop between two equal vowels (`faaapu` faʼaapu). Test: the Universal Declaration of Human Rights, marks taken away, share of words
read as with them: 72.0% before, 85.5% after (2,283 words, the part the list was checked on), 39.3% before, 65.1% after (616 words, unseen part).
The list is used only for marks that the text given in one call does not have (`[unmarked]` in the rule file), tārava and ʼeta each for itself; a single word is read as unmarked. Marked text (104 paragraphs of the Tahitian
Wikipedia and the Declaration, 3,270 words) then reads exactly as without the list; before, 14 words of it changed (`ratou`, `tane`).

## Known gaps

* In texts without ʼeta and tārava words outside the list lose them; `o`, `e`, `ua`, `ia`, `ona`, `papa`, `taua`, `horo` have two readings and stay plain. `tera` is read tērā as the word list has it, not checked against the dictionary of the Academy.
