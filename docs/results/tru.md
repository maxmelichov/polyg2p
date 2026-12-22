# Turoyo (`tru`)

`data/rules/tru.rules` reads the pointed West Syriac script. Tur Abdin Turoyo in its common features. Letter values and number words written
from general knowledge, no source opened; the pointed script was checked against the dev part of the gold.
Numbers to 999,999;
the hundreds 400 to 900 are formed like the attested `tləθmo` 300 and need a speaker's check.

**Status: indicative**. Gold: headwords with vowel points and
their IPA from the English Wiktionary (category Turoyo lemmas, CC BY-SA, evaluation only), singular forms.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 127 | 84.3% / 3.9% | 96.9% / 1.5% |
| test | 29 | 79.3% / 25.3% | 82.8% / 23.5% |

Test was run twice (the gold parser was repaired in between, on a dev row; the numbers did not move). Five of the 29 words miss,
by a wide distance; the rows were not read, so whether they are gold artefacts is not known.

Folded (`tools/collapse_tru.py`): a glottal stop before a first vowel, `ɑ` for `a`, `y` for `j`. No espeak voice. Unpointed words come
out as consonants.
