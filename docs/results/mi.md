# Māori (`mi`)

Rules in `data/rules/mi.rules`, the general standard with macrons. `wh` is f, `r` a tap, `ng` ŋ. Stress falls on the first long vowel,
else on the first diphthong that is not final, else on the first syllable, at most four moras from the end; `whaka-` is not stressed.
Numbers are native up to `mano` (1000), then `miriona`.

Sources: Wikipedia "Māori phonology"; numbers: Wiktionary, category and appendix of Māori numerals, and UniNum (Ritchie et al. 2019, CC BY 4.0).

The gold writes `ɸ` for `wh` (older speech); the narrow gold and most speakers today have f. This is the only difference left after the
collapse file.

## Scores

`tools/eval_rules.py mi`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_mi.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| mri_latn_broad | dev (811) | polyg2p | 58.8% / 9.7% | 99.9% / 0.0% |
| mri_latn_broad | dev (811) | espeak | 36.6% / 19.1% | 40.1% / 17.6% |
| mri_latn_broad | test (194) | polyg2p | 61.9% / 8.9% | 100.0% / 0.0% |
| mri_latn_broad | test (194) | espeak | 35.6% / 17.5% | 39.7% / 16.1% |

## Words typed without marks

399 frequent words are read with their long vowels when they are typed without macrons (`tetahi` tētahi, `Maori`), from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0), Unicode CLDR and a short list
of grammatical words (`tools/polynesian_marks.py`). Double vowels are long, the Waikato spelling (`Maaori`, `waahi`), but not after `whak-` (`whakaaro`) and in `manaaki`. Test: pages of the
Māori Wikipedia, macrons taken away, share of words read as with them; the lists were checked on two thirds of the words:

| | before | after |
|---|---|---|
| running text, 6,763 words, checked part | 78.3% | 89.3% |
| running text, 1,936 words, unseen part | 72.1% | 83.4% |
| words of the gold, unseen part (327) | 66.1% | 74.9% |

The list is used only when the text given in one call has no macron anywhere (`[unmarked]` in the rule file). Marked text (79 paragraphs of the Māori Wikipedia, 6,535 words) then
reads exactly as without the list; before, 47 words of it changed (`kaore`, `mo`). The same paragraphs without their macrons: 80.7% without the list, 90.8% with it (4,497 words, two thirds of
the vocabulary), 74.1% and 86.6% (1,381 words, the other third).

A word of a word list is a text of one word. Nothing tells whether its writer uses macrons, so it is read as unmarked, as people type: `wharangi`, `koura`, `karani` of the gold, which are plain on
purpose, get long vowels. Development part 58.8% / 99.9% (broad / lang) without the list, 58.2% / 98.6% with it. The same words in a line that has a macron are read as without the list, 99.9%.

## Known gaps

* Stress is not scored (the gold has none); English loans and compounds do not always follow the rule.
* In texts without macrons words outside the list lose them; `ko`, `ana`, `tana`, `mana`, `tau` and the like have two readings and stay short.
