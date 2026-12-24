# Hawaiian (`haw`)

Rules in `data/rules/haw.rules`, the standard of the revitalised language. The spelling with ʻokina and kahakō is phonemic. `'`, `’`
and `` ` `` next to a letter are read as the ʻokina. Letters outside the alphabet are read with the sound they are borrowed with
(`Gaberiela` kapeliela, `Betelehema` pekelehema). Stress: a long last vowel or a last diphthong, else the penult. Numbers are the
modern counting (`iwakāluakūmākahi`, `haneli`, `kaukani`).

Sources: Wikipedia "Hawaiian language", "Hawaiian phonology"; numbers: UniNum (Ritchie et al. 2019, CC BY 4.0), Wiktionary.

## Scores

There is no collapse file; `lang` equals `broad`.

`tools/eval_rules.py haw`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_haw.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| haw_latn_broad | dev (1734) | polyg2p | 99.4% / 0.1% | 99.4% / 0.1% |
| haw_latn_broad | dev (1734) | espeak | 60.8% / 8.3% | 60.8% / 8.3% |
| haw_latn_broad | test (411) | polyg2p | 99.5% / 0.1% | 99.5% / 0.1% |
| haw_latn_broad | test (411) | espeak | 59.1% / 8.3% | 59.1% / 8.3% |

## Words typed without marks

177 frequent words are read with their ʻokina and kahakō when they are typed without (`poe` poʻe, `olelo` ʻōlelo), from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0),
Unicode CLDR and a short list of grammatical words, numbers and islands (`tools/polynesian_marks.py`). Any other word typed without marks has the glottal stop between two
equal vowels (`hoonaauao` hoʻonaʻauao). Test: running text with marks (Hawaiian Wikipedia and the Universal Declaration of Human Rights), marks taken away, share of
words read as with them; the lists were checked on two thirds of the words:

| | before | after |
|---|---|---|
| running text, 7,156 words, checked part | 70.5% | 80.6% |
| running text, 1,891 words, unseen part | 66.3% | 74.1% |
| words of the gold, unseen part (706) | 50.0% | 61.5% |

The list is used only for marks that the text given in one call does not have (`[unmarked]` in the rule file): kahakō and ʻokina count each for itself, because texts often have the ʻokina alone (the Declaration of Human Rights without its kahakō:
81.9% of 2,425 words read as with them before 2026-12-24, 89.4% after). Marked text (164 paragraphs of the Hawaiian Wikipedia and the
Declaration, 8,365 words) then reads exactly as without the list; before, 19 words of it changed. The same paragraphs typed plain: 73.1% without the list, 83.7% with it (6,200 words, two thirds of the
vocabulary), 68.7% and 73.3% (1,584 words, the other third).

A word of a word list is a text of one word. Nothing tells whether its writer uses the marks, so it is read as unmarked, as people type: `hoku`, `ili`, `makaaniani`, `nae` of the gold are read hōkū, ʻili,
makaʻaniani, naʻe: development part 99.4% without the list, 99.1% with it, and 99.4% for the same words in a line that has a mark.

## Known gaps

* In texts without ʻokina and kahakō words outside the list lose them; `o`, `ia`, `ana`, `wahi`, `kaua`, `nana` and the like have two readings and stay plain. `na` is read nā (the plural article), the far more frequent one; `na` "by, for" is lost in such texts.
* The number words agree with the converter of the University of Hawaiʻi at Hilo (wehe.hilo.hawaii.edu/numbers.php).
* Stress is not scored (the gold has none); secondary stress and the stress of long compounds are not marked.
* `w` is always written w; many speakers have v between vowels.
