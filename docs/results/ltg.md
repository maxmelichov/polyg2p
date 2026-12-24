# Latgalian (`ltg`)

Rule file `data/rules/ltg.rules`, no lexicon. Orthography of 2007. Notation: palatalized `Cʲ` before front vowels and through
clusters, `æ ɛ` open and closed e, `ɨ` y, `uɔ iɛ` uo ie, `w` for v in the coda, `nts` for -ns. Initial stress.

Sources: Wikipedia "Latgalian phonology", "Latgalian language" (after Nau 2011); Wiktionary (Latgalian cardinal numbers, after Andronov 2008).

| WikiPron `ltg_latn_narrow`, uniform | n | word acc broad / lang | PER broad / lang | espeak-ng lang |
|---|---|---|---|---|
| dev (2026-12-22) | 395 | 30.9% / 85.3% | 14.6% / 2.9% | 10.1%, PER 40.5% |
| test, scored once | 87 | 29.9% / 88.5% | 14.6% / 2.8% | 18.4%, PER 36.1% |

The broad score is low because the gold marks the two tones, which the orthography does not write and we do not output;
`tools/collapse_ltg.py` drops them (and folds `ŋ ~ n`). espeak-ng's output uses another vowel notation, so its number is not
a fair phonetic comparison.

Gaps: open or closed e in stems (`students`, `lels`) and `ei` (`veirs` `æi`, `meils` `ɛi`) is lexical; the soft final -s of old
i-stems (`zivs`, `uops`); words stressed on a later syllable (`itei`); tones.

Scored once at commit b79d1df. Changed since (dev 85.3% -> 85.3%): `+` plus and `£` muorcīnis corrected after the Latgalian Wikipedia,
the word for the decimal comma removed (not attested there; 3,5 is read as two numbers).

The soft final -s after a soft consonant (`-ņs`, `-ļs`) and `čs` as a long t͡ʃʃ follow the Latgalian Wikipedia (Latgalīšu volūda); dev stays at 85.3%.
The [Latvian article](https://lv.wikipedia.org/wiki/Latgaliešu_valoda) confirms `vīns`, `divi` and `tyukstūša`.
