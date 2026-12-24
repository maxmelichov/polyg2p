# Volapük (`vo`)

Rule file `data/rules/vo.rules`, no lexicon. One letter, one sound; `c j z` as voiceless `tʃ ʃ ts`, ä `ɛ`, ö `ø`, ü `y`. Stress on
the last vowel; the question clitic -li keeps the stress of its word. Numbers to 999,999,999, one word per group of three digits.

Sources: Wikipedia "Volapük"; numerals from Wiktionary (number list for Volapük) and the grammar at volapuk.evertype.com.

WikiPron `vol_latn_broad`; "lang" folds the voiced variants of c j s z that the norm allows, a/ɑ and r/ɾ (`tools/collapse_vo.py`).

| | n | broad / lang | PER |
|---|---|---|---|
| dev (2026-12-22) | 349 | 90.5% / 97.1% | 2.4% / 1.0% |
| test, scored once | 93 | 93.5% / 97.8% | 1.5% / 0.4% |

Not covered: the secondary stress of compounds, words for the decimal comma, % and minus (no source found), letter names in acronyms.
No espeak-ng voice. The gold has no stress.
