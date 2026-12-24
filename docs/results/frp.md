# Arpitan, Francoprovençal (`frp`)

Status: indicative. Rules in `data/rules/frp.rules`: the phonetic spellings of Savoy (Graphie de Conflans) and the Aosta Valley. `sh zh` are `θ ð`,
`ts dz tch dj` affricates, `ly` `ʎ`, `ny` `ɲ`, `eû` `ø`, `eu` `œ`, `ô` `o`, `â` `ɑ`, final e `ə`. An underlined vowel carries the stress, else a final -e -a -o gives the penult.

Sources: Wikipedia (fr) "Francoprovençal" (table of the Graphie de Conflans with IPA); Wikipedia "Franco-Provençal"; Chan's numerals (Lyon).

**Score.** WikiPron `frp_latn_narrow`, development part (191 words, 2026-12-22): 84.3%, 4.6% phone errors; without the fold of `tools/collapse_frp.py` (final e
as `ᵊ` or `ə`) 67.5%, 8.1%.

## Known gaps

* The etymological ORB spelling, used by the Arpitan Wikipedia, stands for all dialects at once; its words come out letter by letter and are often wrong.
* The dialects differ much; `sh` is also `ʃ`, open and closed o vary. Stress without the underline is a guess for words in -a -o. No `%` word.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **80.0%** of 45 words, 5.8% phone errors (without the folds of `tools/collapse_frp.py`: 68.9%).
