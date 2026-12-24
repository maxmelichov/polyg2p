# Cebuano (`ceb`, also `bisaya`)

Rules in `data/rules/ceb.rules`, Cebu City standard. The spelling is phonemic apart from the stress and the glottal stop. The
glottal stop is written before a first vowel, between vowels and for a hyphen before a vowel (`tan-aw` tanʔaw). Accents of careful
texts are read: `á` stress, `â` stress and final `ʔ`, `à` final `ʔ`. Without accents the stress is on a closed penult, on the last
syllable of loans in `-yon`, `-l`, `-r`, else on the penult.

Stress, final glottal stops and hyphens come from J. U. Wolff, *A Dictionary of Cebuano Visayan* (1972; "Copyright is claimed until 1982.
Thereafter, all portions of this work covered by this copyright will be in the public domain"; Project Gutenberg 40074): 54,939 word forms of its
headwords, derived forms and examples, of which the file lists the 17,487 the rules misread (`tools/ceb_accents.py`). A word outside the list
takes the accents of its root after a prefix (`nagkalayo`; the dictionary, 5.11: "an affixed form has the stress on the same syllable as the root")
and before the linker *-ng*. Numbers are native to ten and Spanish-derived above it
(`baynte uno`, `mil nuybe siyentos setentay otso`), as is common for counts over ten, years, money and large numbers.
`ng` before `l` is ŋ (`kinahanglan`), before `r` and in a few Spanish words ŋɡ.

A grave accent before a consonant is stress (`lumàd`), a macron a long stressed vowel (`malā`).

Sources: KWF, "Giya sa Ortograpiyang Sinugbuánong Binisayâ" (2022, https://kwfwikaatkultura.ph/wp-content/uploads/2024/03/Sebwano.pdf: accents, abbreviations); Wikipedia "Cebuano language", "Cebuano numerals"; Wolff's dictionary, introduction sections 3 and 4.

## Scores

`tools/eval_rules.py ceb`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ceb.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ceb_latn_broad | dev (3108) | polyg2p | 87.5% / 2.6% | 89.1% / 2.4% |
| ceb_latn_broad | test (787) | polyg2p | 85.6% / 3.2% | 87.0% / 2.9% |

2026-12-23, with the list of 17,487 words. Development figures: a third of the words (sha256 of `u` + word, % 3 = 0) was not looked at, but was scored with
every version too. The test words were not scored again, so the table above is from before the list:

| words | before | after | final `ʔ` right, before | after |
|---|---|---|---|---|
| looked at (2070) | 88.9% | 90.5% | 96.7% | 98.1% |
| not looked at (1038) | 89.3% | 91.5% | 96.1% | 98.5% |

85.6% of the running words of two syllables and more in 1,902 Tatoeba sentences are forms of the dictionary.

## Known gaps

* Stress is not scored: the gold has none. The rule for prefixes gives the accents of the dictionary for 85.0% of the 20,068 forms of it that are
  prefix + another form (the penult rule: 63.6%). Words without a known root are guessed.
* That a prefixed word outside the list has the accents of its root is a guess for the other 15%. So is this: an entry with a hyphen is used for a word
  written without one only from seven letters on (`batanon` = *batan-on*, but `tasi` is not *tas-i*).
* Words with two readings (*báta* gown, *bátà* child) take the one that is more frequent in the dictionary's examples.
* Spanish and English names (`j`, `ia`, `ao`) are read by simple rules; native numbers above ten (`kaluhaan ug usa`) are
  also used, and in `ika-20` they are the rule; digits are read with the Spanish ones there too.
* From a million on, the count of millions is native and the rest Spanish-derived (`usa ka milyon singko`).

2026-12-23: a unit after a number is said without the plural word `mga` (`3 km` tulo ka kilometro).
