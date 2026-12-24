# Chichewa (`ny`)

Rule file `data/rules/ny.rules`: Chichewa / Chinyanja, standard orthography. `l r` are one sound `ɽ`, `b d` implosive `ɓ ɗ` except after a nasal, `ng'` `ŋ`, `ps bz` `psʲ bzʲ`; `m` before a
consonant that is not labial is syllabic. Stress is on the penult. Tone is not in the spelling and is not written.

Numbers: 0 to 100 and the powers of ten from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy); 1 is chimodzi,
200 mazana awiri, 2000 zikwi ziwiri as in the Wiktionary translations of the English number words; mamiliyoni as in the FLORES-200
sentences. ndi joins every part.

## Accuracy

Gold: the English Wiktionary's Chichewa entries (kaikki.org extract, CC BY-SA, evaluation only), 1,678 rows, split by `sha256(word) % 5`. The same transcriptions are in
WikiPron; many come from the Wiktionary pronunciation module, itself a set of rules.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 1,251 words | 41.5% / 97.5% | 14.2% / 0.5% |
| test, 295 words, scored once 2026-12-22 | 37.6% / 98.0% | 15.2% / 0.3% |

The broad errors are the tone marks and the raised signs (`kʷ`, `sʲ`) of the gold. Stress: 90.9% of 1,240 dev words and 92.1% of 290 test
words; the rest is counting, since the gold does not count a syllabic `m` as a syllable.

espeak-ng has no voice for the language.

## Known gaps

* The numbers 1 to 5 agree with the noun in speech; one form is read. English number words are common above 100.
* `b d` in some loans stay plain (`dotolo`).
* English month and place names keep some English letters in the gold.

## 2026-12-23: foreign names

`c` without `h` is no Chichewa letter: `s` before `e i y` (`Association`), else `k`; `ck` and a doubled consonant are one consonant (`satellite`, `Blacks`); the
consonant table of Wikipedia "Chewa language" has no long ones. An acronym joined by a hyphen is spelled. The development score did not change (97.6% `lang`).

The same page has `l r` as `[l]` at the start of a word and a flap inside; Wiktionary has the flap everywhere, which is kept.
