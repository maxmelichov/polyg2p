# Mooré (`mos`)

Rule file `data/rules/mos.rules`: Mooré (Burkina Faso) in the official orthography. `ɩ ʋ` are `ɪ ʊ`, a tilde is a nasal vowel, doubled letters are long, `r` is `ɾ`. `y` before a nasal vowel is `ɲ` (`yĩnga` `ɲĩŋɡa`): French Wikipedia "Moré". This came after the scores below.

## Accuracy

Gold: the English Wiktionary's Mooré entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 66 words | 16.7% / 92.4% | 34.8% / 2.6% |
| test, 14 words, scored once 2026-12-22 | 28.6% / 100% | 17.1% / 0.0% |

The broad errors are the tone marks of the gold. After the test run the table of one-letter words was repaired (`a b d f m n` are words, not letter names); the test set has none of them.

espeak-ng has no voice for the language.

## Known gaps

* `g` between vowels is `ɣ` in some examples of French Wikipedia (`paga`, `biiga`, `bugum`); the page states no rule, and `ɡ` is written.
* Tone is not in the spelling and is not written.
* Number words come from E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), UniNum (Ritchie et al. 2019, CC BY 4.0) and the FLORES-200 sentences, not checked by a native speaker.
