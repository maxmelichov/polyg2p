# Sidaama (`sid`)

Rule file `data/rules/sid.rules`: Sidaama in the Latin orthography of 1993. `c ch x q ph dh` are `tʃʼ tʃ tʼ kʼ pʼ ɗ`, `ʼ` is `ʔ`, doubled letters are long.

## Accuracy

Gold: WikiPron `sid_latn_broad`, CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 234 words | 90.2% / 96.6% | 3.4% / 1.0% |
| test, 63 words, scored once 2026-12-22 | 85.7% / 93.7% | 4.3% / 1.0% |

The broad errors are double consonants written as two letters.

The test words were looked at twice on 2026-12-22: once with this file (above), once with another rule file for the same language
written in parallel and dropped since (84.1% / 95.2%, PER 4.5% / 0.9%). Only totals were read, no test error, and neither file was changed
afterwards.

espeak-ng has no voice for the language.

## Known gaps

* Pitch accent is not written.
* Number words 31 to 99 and above 100 follow the pattern of 21 and 11; no word for 0 or the million.

Changed 2026-12-22 after the test score: stress is written: a long last vowel, else the vowel before the last. This fits all 234 dev words
of the Wiktionary list. Segments are unchanged, so the scores above stand.

## 2026-12-23: sources in the language itself

Anbessa Teferra, "The Past and Present Orthographies of Sidaama" (Ethiopian Journal of Languages and Literature XV, 2019): `ʼʼ` is the single glottal stop, and `dh ch ny` between vowels are
long also where the letter is written once (`badhe` `baɗːe`). He also has a single `ʼ` for the long stop and `ph` always long; the word list has both short, so they stay. Numbers: his table in Chan
(Numeralbank copy) and the grade 4 pupil's book (`tonaa lame`, `lemiina settu`). `10%` xibbuyi tonne. Development score unchanged.

0 is read in Amharic; this is our choice, no source for the language says so.
