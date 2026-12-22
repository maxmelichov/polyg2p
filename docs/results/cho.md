# Choctaw (`cho`)

The traditional spelling (ʋ / v ə, u ʊ, e iː, underlined nasal, hl / lh ɬ) and the modern one with doubled vowels. A vowel is added between h and a voiced consonant; the second of two light syllables is long (talowa taloːwa). Built on `cic.rules`.

Notation (`tools/collapse_cho.py`): the lax and tense values of the three short vowels, pitch accents, the unwritten final h / ʔ of nouns.

Known gap: the traditional spelling leaves most long and nasal vowels out (ahli ãːɬih), which is nearly all of the remaining error; a dictionary with length would be needed.

Numbers: Choctaw Nation forms (pokoli tuklo akucha achʋffa).

Sources: Wikipedia (Choctaw language); number words from general knowledge. Further reading (not consulted): Broadwell, A Choctaw
Reference Grammar (2006).

## Scores

Gold: cho_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 110 | polyg2p | 12.7% / 29.6% | 75.5% / 7.3% |
| test | 30 | polyg2p | 10.0% / 31.7% | 80.0% / 5.7% |
