# Tarifit (`rif`)

Rule file `data/rules/rif.rules`: Riffian of the Nador area in the Latin Berber orthography. `b d t ḍ` are the spirants `β ð θ ðˤ` unless long or after a nasal; `ř` is `ɾ`; an `r` after a vowel is not a consonant but changes the vowel (`ur` `ɔa`).

## Accuracy

Gold: the English Wiktionary's Tarifit entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 1,436 words | 11.4% / 86.4% | 43.4% / 3.2% |
| test, 351 words, scored once 2026-12-22 | 9.7% / 82.1% | 46.5% / 4.1% |

The gold is narrow: it writes three vowels for `a`, lax `ɪ ʊ`, and emphasis on every sound of an emphatic word. `lang` folds the allophones and asks only whether a word is emphatic.

espeak-ng has no voice for the language.

## Known gaps

* Emphasis that the spelling does not show (`axmar`, `iɣzar`).
* `t d` stay stops in recent loans (`danita`, `azidan`) and some endings.
* Numbers are not read: no checked source for the compound numerals was found.
