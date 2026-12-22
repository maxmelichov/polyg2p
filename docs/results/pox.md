# Polabian (`pox`)

Rule file `data/rules/pox.rules`, no lexicon. Reads the scholarly transcription (Polański and Sehnert 1967), not the German-based
spellings of the 18th-century records. Notation: `ɐ ə` ă ĕ, `ɒ` å, `y œ` ü ö, `ɔ̃ ã` ǫ ą, soft consonants `Cʲ`.

Sources: Wikipedia "Polabian language", Wiktionary "About Polabian" (letters).

| WikiPron `pox_latn_broad`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 242 | 92.1% | 1.8% |
| test, scored once | 73 | 89.0% | 2.4% |

Small gold, so indicative. Most differences are `aʏ` for a part of the words with au, not visible in the transcription.
The accent is disputed; the last full vowel is stressed (Trubetzkoy, Olesch). Numbers are not read: the attested numerals
have no regular system above 20. No espeak-ng voice.
