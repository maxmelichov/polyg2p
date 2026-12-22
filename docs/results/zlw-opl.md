# Old Polish (`zlw-opl`)

Rule file `data/rules/zlw-opl.rules`, no lexicon. The late stage (15th century) in the normalized spelling of dictionaries, not the
spellings of the manuscripts. Notation: `r̝` rz, `ʃʲ ʒʲ t͡ʃʲ t͡sʲ lʲ` sz ż cz c l, `ɫ` ł, `æ̃ ɑ̃` ę ą, `o` ó, `ɒ e` for the old long a and e where a
rule predicts them. Initial stress. There is no ISO 639-3 code; `zlw-opl` is Wiktionary's.

Sources: Wikipedia "Old Polish" (sounds, loss of length, accent); Wiktionary (notation, numerals).

Gold: Wiktionary transcriptions (kaikki.org, evaluation only), rows of the 15th century and of the 10th-15th together; every word but four
has a 15th-century row. "lang" folds what the spelling cannot decide (`tools/collapse_zlw_opl.py`: ɒ/a, ɛ/e, softness before i, ʃʲ/ʃ).

| | n | broad / lang | PER |
|---|---|---|---|
| dev (2026-12-22) | 2440 | 84.8% / 98.0% | 2.5% / 0.4% |
| test, scored once | 608 | 85.0% / 97.5% | 2.7% / 0.5% |

Gaps: ɒ and e inside words are lexical (trawa, para). 11, 13, 14 and 16-19 are formed after the attested dwanaście, piętnaście; the plural
of tysiąc was not found, so 2000 and up is approximate. No espeak-ng voice; stress not measured.
