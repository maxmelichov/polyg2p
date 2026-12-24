# Ilocano (`ilo`)

Rules in `data/rules/ilo.rules`, the northern (Amianan) standard: `e` is `ɛ` in every word (southern speakers have `ɯ` in native
ones). `i u` before a vowel are glides (`kuarta` kwarta), doubled consonants are kept, the glottal stop is written before a first
vowel and between vowels, `ts` is `tʃ`. Stress: last syllable after a closed penult (`addá`), not before `ŋk` and not in loans with
`o`, `ie`, `ue` there; else the penult. Numbers are the native ones (`sangapulo ket lima`).

Sources: Wikipedia "Ilocano language" (phonology, prosody); Komisyon sa Wikang Filipino, "Tarabay iti Ortograpia ti Pagsasao nga Ilokano" (vowel
pairs, numbers: `tallo gasut uppat a pulo ket lima` 345).

## Scores

`tools/eval_rules.py ilo`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ilo.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ilo_latn_broad | dev (756) | polyg2p | 68.7% / 6.7% | 88.6% / 2.6% |
| ilo_latn_broad | test (175) | polyg2p | 73.1% / 5.8% | 86.3% / 2.9% |

The dev row is of the present rules (final `ao` of `tao`, `sao` and three numerals changed after the test, and *kua, kukuak, kadakuada, kenkuana* with a vowel u: 86.9% -> 88.5%, 13 words); the test row was measured with the rules of 2026-12-22.

## Stress

764 words and roots carry their stress from the Austronesian Comparative Dictionary
(CC BY 4.0), also with the usual prefixes and suffixes. New in the general rule: two vowels before a last consonant have it on the second (`taaw`, `saan`, `laeng`; so 135 of 229 forms of the dictionary, the others, `daan`, `nabaaw`, are in the list), loans in `-io -ia` on the syllable before (`demonio`).

Reference: the stress marks of the English Wiktionary (evaluation only, words of the test split left out). A third of the words was set aside and
not looked at. Before the list → with it, 2026-12-24:

| words | place of the stress | stress and final glottal stop |
|---|---|---|
| seen (473) | 68.3 → 75.7% | 68.1 → 75.5% |
| unseen (261) | 64.4 → 75.5% | 64.4 → 75.5% |

## Known gaps

* The loan rule (stress before -sta -nta -rno) is wrong for native words: `kasta`, `napintas`, `maurnong` are in the list, others are not. `baka`, `sapa`, `nabasa` are left out, since the dictionary has another word than the common one. The forms with a suffix
  that the dictionary lists were added on 2026-12-24; the reference has two words less with them (76.2 → 75.5% of the unseen part).
* Stress of open penults is lexical and not written (`káyo` tree, `kayó` you); outside the list the file says penult.
* Final `-ao` is two syllables in `tao`, `bao`, `sao` and words formed from them, else aw; the spelling does not tell them apart.
* `o` of a last syllable is written `o` (many speakers have u).
* The palatal readings of `si di ti` before a vowel (`probinsia` with ʃ) are left as `sj dj tj`.
