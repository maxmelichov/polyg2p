# Dalmatian (`dlm`)

Rule file for Vegliote, the variety of the last speaker, Tuone Udaina. The sounds are those of the article
[Dalmatian language](https://en.wikipedia.org/wiki/Dalmatian_language) (consonant table, sample text), except v, which most of Wiktionary's transcriptions write β. The
spelling rules were found on the development part of the list below, not in a description: c is k before e and tʃ before i, final -o is ə, final -n is ŋ, v is β.

Gold: WikiPron `dlm_latn_broad` and the kaikki.org extract (185 words, so the test part is only 30 words: indicative).
`tools/collapse_dlm.py` folds the spellings of the glides (i̯ ĭ j, u̯ ŭ w).

| 2026-12-22 | dev (155) | test (30) |
|---|---|---|
| broad, word accuracy / PER | 72.9% / 5.2% | 63.3% / 6.7% |
| with the fold | 91.0% / 2.1% | 80.0% / 3.9% |
| stress | 96.6% | 95.8% (24) |

Not in the spelling: ts or dz for z, stress before a final vowel. Numbers: Russian Wikipedia "Далматинский язык" (after Repina and Narumov; 1 to 20, the tens, 100,
1000; `viánt ioin` 21), hundreds as in Wiktionary's *doiciant*. No source has a zero (it is read in Italian, our choice) or a million; a million is read as a thousand thousands.

The test part was scored once, at commit 6d3ceaf; only the header, the letter ṅ and the numbers changed since. espeak-ng has no voice for it.
