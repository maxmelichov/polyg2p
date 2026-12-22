# Mauritian Creole (`mfe`)

Rule file `data/rules/mfe.rules`: Kreol Morisien in the 2011 spelling. `an en in on` are nasal vowels, `nn` keeps the `n`; `r` is `ʁ` before a vowel and lengthens a vowel before it.

## Accuracy

Gold: the English Wiktionary's Mauritian Creole entries (kaikki.org extract), CC BY-SA, evaluation only, split by `sha256(word) % 5`.

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 256 words | 60.9% / 84.8% | 9.3% / 4.1% |
| test, 57 words, scored once 2026-12-22 | 63.2% / 78.9% | 10.3% / 7.0% |

The gold has several transcribers: `r` is written `ʁ ɰ ɹ ɾ`, `lang` treats them as one.

espeak-ng has no voice for the language.

## Known gaps

* `t d` before `i` are [tʃ dʒ] for many speakers (`tantinn`); the gold is split and the plain sound is written.
* English and Indian loans in their own spelling (`pujari`, `kalash`).
* Number words come from omniglot.com, not checked by a native speaker.
