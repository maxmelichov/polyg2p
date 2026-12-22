# Ilocano (`ilo`)

Rules in `data/rules/ilo.rules`, the northern (Amianan) standard: `e` is `ɛ` in every word (southern speakers have `ɯ` in native
ones). `i u` before a vowel are glides (`kuarta` kwarta), doubled consonants are kept, the glottal stop is written before a first
vowel and between vowels, `ts` is `tʃ`. Stress: last syllable after a closed penult (`addá`), not before `ŋk` and not in loans with
`o`, `ie`, `ue` there; else the penult. Numbers are the native ones (`sangapulo ket lima`).

Sources: Wikipedia "Ilocano language" (phonology, prosody), "Ilocano numbers".

## Scores

`tools/eval_rules.py ilo`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ilo.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ilo_latn_broad | dev (756) | polyg2p | 68.5% / 6.7% | 86.9% / 2.9% |
| ilo_latn_broad | test (175) | polyg2p | 73.1% / 5.8% | 86.3% / 2.9% |

## Known gaps

* Stress of open penults is lexical and not written (`káyo` tree, `kayó` you); the file says penult.
* `o` of a last syllable is written `o` (many speakers have u).
* The palatal readings of `si di ti` before a vowel (`probinsia` with ʃ) are left as `sj dj tj`.
