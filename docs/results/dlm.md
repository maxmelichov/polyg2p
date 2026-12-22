# Dalmatian (`dlm`)

Rule file for Vegliote, the variety of the last speaker, in the spellings that go back to M. G. Bartoli, *Das Dalmatische*
(1906): c is k before e and tʃ before i, final -o is ə, final -n is ŋ, v is β.

Gold: WikiPron `dlm_latn_broad` and the kaikki.org extract (185 words, so the test part is only 30 words: indicative).
`tools/collapse_dlm.py` folds the spellings of the glides (i̯ ĭ j, u̯ ŭ w).

| 2026-12-22 | dev (155) | test (30) |
|---|---|---|
| broad, word accuracy / PER | 72.9% / 5.2% | 63.3% / 6.7% |
| with the fold | 91.0% / 2.1% | 80.0% / 3.9% |
| stress | 96.6% | 95.8% (24) |

Not in the spelling: ts or dz for z, stress before a final vowel. Numbers are not read, the series is not complete.
