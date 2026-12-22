# Acehnese (`ace`)

Rules in `data/rules/ace.rules`, the EBAYD spelling and the older one with `ë`. `eu` is ɯ, `ö` ʌ, `ô` o, `o` ɔ, `é` e, `è` ɛ; `ië uë euë èë oë` are iə uə ɯə
ɛə ɔə; a last `k` is ʔ; an apostrophe before a vowel makes it nasal. Stress on the last syllable.

Sources: Wikipedia "Acehnese language"; Omniglot, numbers in Acehnese.

## Scores

`tools/eval_rules.py ace`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ace.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ace_latn_broad | dev (223) | polyg2p | 92.8% / 1.7% | 96.4% / 1.0% |
| ace_latn_broad | test (44) | polyg2p | 90.9% / 2.9% | 93.2% / 2.4% |

## Known gaps

* Texts without the marks (`e` for é, è; `o` for ô, ö) lose those vowels.
* The northern nasals before oral vowels (nᵈ) are written n.
