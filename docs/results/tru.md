# Turoyo (`tru`, `tru-latn`)

`data/rules/tru.rules` reads the pointed West Syriac script, `data/rules/tru-latn.rules` the Latin alphabet of the Surayt textbooks
(`š č ž j ġ ḏ ṯ ḥ ṭ ṣ ḍ`, `c` or `ʿ` for ayin, `ë` ə). Tur Abdin Turoyo in its common features. Letter values and number words written
from general knowledge, no source opened; the pointed script was checked against the dev part of the gold. Further reading (not
consulted): Jastrow, *Laut- und Formenlehre des neuaramäischen Dialekts von Mīdin*. Stress on the last syllable but one; endings that
move it are not marked in either script. Numbers to 999,999;
the hundreds 400 to 900 are formed like the attested `tləθmo` 300 and need a speaker's check.

**Status: indicative** (the Latin file: unmeasured; it shares the sounds and the stress). Gold: headwords with vowel points and
their IPA from the English Wiktionary (category Turoyo lemmas, CC BY-SA, evaluation only), singular forms.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 127 | 84.3% / 3.9% | 96.9% / 1.5% |
| test | 29 | 79.3% / 25.3% | 82.8% / 23.5% |

Test was run twice (the gold parser was repaired in between, on a dev row; the numbers did not move). Five of the 29 words miss,
by a wide distance; the rows were not read, so whether they are gold artefacts is not known.

Folded (`tools/collapse_tru.py`): a glottal stop before a first vowel, `ɑ` for `a`, `y` for `j`. No espeak voice. Unpointed words come
out as consonants.
