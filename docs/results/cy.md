# Welsh (`cy`, also `cym`, `cy-north`)

Rule file `data/rules/cy.rules`; the southern accent is `cy-south` (`cy-south.md`).

## Variety and notation

Northern standard, formal register: *u* and clear *y* `ɨ`, *-au* `aɨ`, *-aid -aith* with `ai` (colloquial `a ɛ` is not
written), *chw-* `χw`. Stress on the second-last syllable; on the last in the listed adverbs (*erioed, ymlaen*), in
*Cymraeg*, in verbs in *-hau* and where an accent says so. Only the stressed vowel of a last or only syllable is long
(before *b d g f dd th ch s*, at the end, and before another vowel).

What the spelling hides: *y* (`ɨ` in the last syllable, `ə` before it; the first part of a compound keeps `ɨ`: rule for
*llys-, gwyrdd-, gwyn-*), *wy* (`ʊɨ` in *mwyn, caredigrwydd*; `wɨ` in *gwyn, arwyr, derwydd, conwydd*), *i u* before
*l n r* (long in one-syllable words). `st sp sg` are written as spelled with voiceless or voiced letter; there is no contrast.

Letter values written from general knowledge, no source opened; checked against the dev part of cym_latn_nw_broad. Further reading (not
consulted): Ball & Jones, *Welsh Phonology* (1984); S. J. Hannahs, *The Phonology of Welsh* (2013). Number words: Unicode CLDR (decimal
system, *un deg un*).

## Accuracy (2026-12-22), WikiPron `cym_latn_nw_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds the notation listed in `tools/collapse_cy.py`.

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 11 962 | 82.6% / 3.2% | 90.8% / 1.7% |
| **test** | 2 849 | 82.9% / 3.3% | **90.5% / 2.0%** |

espeak-ng `cy` on the same test words: 28.4% / 19.3% lang. With its symbols converted (`ø` = `ɨ`, `x` = `χ` left as
is) it gets 45.3% / 12.6% on dev; it lengthens vowels as in the south and writes *rh* as `hr`.

## Known gaps

* Loans with a short vowel (*bag, jwg, bws*) get the long vowel of native words, unless they carry the grave accent.
* `ŋɡ` in loans (*Angola, mango*) is read `ŋ` as in *angau*; before *l w* it is `ŋɡ`.
* *cyd-* is read `kəd`; the gold has `kəd`, `kɨd` and `kɨːd`.
* Traditional numerals (*un ar ddeg, deuddeg, ugain*), used for the time and dates, are not chosen; feminine numbers
  before nouns need the noun.
* Words in *si* + vowel are read `ʃ` (*siop, geisio*); learned words with `sj` (*Asia*) are not told apart.
