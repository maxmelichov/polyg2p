# Jejueo (`jje`)

Rules in `data/rules/jje.rules`, Hangul with ᆞ ɒ and ᆢ jɒ: linking, aspiration, tensing, nasals, ll, voicing between voiced sounds, ㅅ as ɕ before i and j. Some twenty
examples of the source for changes inside a word were run and agree; those at the seam of compounds are not covered.

**Score.** Reference: WikiPron `jje_hang_narrow` (evaluation only). Development part: **95.6%** of 904 words, 0.9% phone errors; without the folds of `tools/collapse_jje.py`
(sʰ/s, ɭ ʎ/l, k̚/k, æ/e, ɦ/h) 60.0%.

Sources: Wikipedia "Jeju language"; Chan's "Numeral Systems of the World's Languages" (C. Yang, W. O'Grady).

## Known gaps

* Tensing, aspiration and n-insertion at the seam of compounds, and changes across a space.
* Counting is with the own words to 99 and Sino-Korean from 100; the purely Sino-Korean reading of dates and years is not produced. h before w, i has a narrower sound in the list (ɸ, ç).

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **95.3%** of 215 words, 0.9% phone errors (without the folds of `tools/collapse_jje.py`: 59.1%).

2026-12-23: the official spelling (제주어 표기법, notice 2014-115, articles 13 and 20, https://ko.wikisource.org/wiki/제주어_표기법) writes the sounds that arise inside compounds
(우영팟, 좁쌀, ㅅ as the final of the first member), so no list of compounds with a hidden tense or ㄴ is needed for text in that spelling.
