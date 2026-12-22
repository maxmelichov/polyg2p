# Standard Moroccan Amazigh (`zgh`)

Rule file `data/rules/zgh.rules`: the 33 letters of IRCAM's Tifinagh, one letter one phoneme, double letters long, `ⵯ` rounds the
consonant before it. No stress, no vowel put into clusters (its main base, Tashelhit, has none). Numbers: 1 to 19, the tens
(`ⴽⵕⴰⵎⵔⴰⵡ`) and `ⵜⵎⴰⴹ`, `ⵉⴼⴹ`, `ⵎⵍⵢⵓⵏ` as found in Tatoeba sentences; `ⵜⴰⵎⵔⴰⵡ` (80) follows the pattern. No word for the decimal
comma was found.

Gold: WikiPron `tzm_tfng_broad`, phonemic, of the closely related Central Atlas Tamazight; there is no gold for the standard itself.
It writes `ɣ x` for `ʁ χ` and a double letter for a long consonant (`tools/collapse_zgh.py`).

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 532 | 62.6% / 15.9% | 98.1% / 0.5% |
| **test** (one look) | 126 | 63.5% / 18.1% | **99.2% / 0.2%** |

The spelling is phonemic, so this measures the letter table, not the accent of a speaker. No espeak voice.

Numbers: ⵙⵉⵎⵔⴰⵡ ⴷ ⵙⵉⵏ 22, ⴽⵕⴰⵎⵔⴰⵡ 30, ⵙⵎⵎⵓⵎⵔⴰⵡ 50, ⵙⵎⵎⵓⵙⵜ ⵜⵎⴰⴹ 500, ⴽⴽⵓⵥ ⵉⴷ ⵎⵍⵢⵓⵏ as in Tatoeba and the FLORES-200 sentences; ⵜⴰⵎⵔⴰⵡ 80
follows the pattern.

