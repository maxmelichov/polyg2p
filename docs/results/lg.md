# Luganda (`lg`)

Rule file `data/rules/lg.rules`: Luganda, standard orthography. Vowel length that the spelling leaves out follows from the context (long after consonant + `w y` and before a
nasal + consonant, short at the end of a word), double consonants are written `ː`, `k g` before `i` and `ky gy` are `tʃ dʒ`, `r` is `ɾ`. Tone is not
written.

Numbers: 1 to 200, 1000 and 2000 from Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Ganda" (F. Katamba); enkumi
ssatu 3000, emitwalo ebiri 20,000, akakadde kamu, obukadde kumi (10 million) and obuwumbi as in the FLORES-200 sentences; the agreeing forms
of the units (gumu, kamu, bubiri) by the noun classes of these words.

## Accuracy

Gold: the English Wiktionary's Luganda entries with IPA (96 pages, CC BY-SA, evaluation only), split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 76 words | 0.0% / 96.1% | 36.1% / 0.8% |
| test, 19 words, scored once 2026-12-22 | 0.0% / 84.2% | 37.0% / 2.2% |

All gold rows mark tone, so no broad row can match; `lang` drops tone and folds `c ɟ` with `tʃ dʒ` and `l` with `r`. The sets are small,
hence `status = indicative`.

espeak-ng has no voice for the language.

## Known gaps

* mu joins every part; not checked by a native speaker.
* Length at the start of a word (`enzige`) is read short, as in the gold.
* Whether a vowel before `Cw` in loans is long (`enkwale`) is not regular.

## 2026-12-23: foreign names

Luganda syllables are open (Wikipedia "Luganda", Phonotactics), so in names `c`
before a consonant or at the end is `k` (`nuclear`, `Arctic`), `ck` `k`, `ph` `f`, `y` between consonants `i`. An acronym joined by a hyphen is spelled.
