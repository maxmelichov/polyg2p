# Hamer (`amf`)

Rule file `data/rules/amf.rules`: Hamer (Ethiopia) in the Latin orthography with accents. An acute is the high tone `˥`, a word of one syllable is high without the mark, doubled letters are long, a word that begins with a vowel begins with `ʔ`.

## Accuracy

Gold: the English Wiktionary's Hamer entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 473 words | 81.4% / 97.0% | 4.7% / 0.8% |
| test, 123 words, scored once 2026-12-22 | 78.9% / 99.2% | 5.3% / 0.1% |

Tones count in every row. The broad errors are narrow detail of part of the gold ([β], [ɾ], aspiration), which `lang` folds.

espeak-ng has no voice for the language.

## Known gaps

* Text without accents is read without tone.
* Numbers are the list of S. Petrollino in Chan's "Numeral Systems of the World's Languages" ("Banna"): by twenties, `éedi kála kaisá` 20, `apó` before the rest. 400 to
  999 are carried on from its 200 (20 x 10); after a thousand the rest stands without a joining word. 400, 1000 x 1000 and the like come out as nested forms (`éedi éedi kála kaisá kaisá`) that no source has. No word for 0.
* The spelling of the Hamer New Testament (no accents; `bh dh th cch`) is not read: its digraphs come out letter by letter. No key to its letters was found.

0 is read in Amharic; this is our choice, no source for the language says so.
