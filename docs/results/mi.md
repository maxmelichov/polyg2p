# Māori (`mi`)

Rules in `data/rules/mi.rules`, the general standard with macrons. `wh` is f, `r` a tap, `ng` ŋ. Stress falls on the first long vowel,
else on the first diphthong that is not final, else on the first syllable, at most four moras from the end; `whaka-` is not stressed.
Numbers are native up to `mano` (1000), then `miriona`.

Sources: Wikipedia "Māori phonology", "Māori language"; Omniglot, numbers in Māori.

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

## Known gaps

* Stress is not scored (the gold has none); English loans and compounds do not always follow the rule.
* Texts without macrons lose the long vowels.
