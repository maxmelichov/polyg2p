# Azerbaijani in Cyrillic (`az-cyrl`)

`data/rules/az-cyrl.rules` respells the Cyrillic alphabet of 1958-1991 (and the letters э ю я й of 1939-1958) in the Latin alphabet, letter for
letter, and `az` reads the result.

**Score.** Reference: Wiktionary's transcriptions of the word in the main script (evaluation only). Words with sha256 % 5 = 0 were kept
apart and scored once (2026-12-22): **94.8%** of 77 words, 0.9% phone errors (without the folds of `tools/collapse_az_cyrl.py`: 31.2%). On
the other 284 (development part): 96.1%. The Cyrillic spellings are those of Wiktionary. On the same words the Latin file
reaches 96.8% on the development part.

Checked 2026-12-22 on the 699 single words that Wiktionary lists as "Cyrillic spelling of" a Latin entry: 694 get the same reading as the
Latin word in `az`; the other five are not the same word or not in this alphabet. All five were looked at, there is no held-out part.
