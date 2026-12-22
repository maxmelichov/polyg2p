# Tashelhit (`shi`)

Rule file `data/rules/shi.rules`: the Latin spelling (`c ɛ ɣ x ḥ`, dotted emphatics, `kʷ` or `k°`), one letter one phoneme, double
letters long. Words may have no vowel and there is no word stress, as Wikipedia, Shilha language, reports (after Ridouane 2008 and
Roettger 2017). Numbers: Berber 1 to 19, then the
Arabic tens, hundreds and thousands of the modern language (Wikipedia, Shilha language). No word for the decimal comma was found, so
`3,5` is read as two numbers. Tifinagh text: use `zgh`.

Gold: WikiPron `shi_latn_broad`. The gold writes `ɣ` for the uvular that its own sources describe as `ʁ`, and long emphatics in two
ways; `tools/collapse_shi.py` folds both.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 400 | 83.5% / 4.7% | 97.5% / 0.6% |
| **test** (first look) | 100 | 83.0% / 4.7% | **95.0% / 1.2%** |

The test words have a second row in `tests/locked/LOOKS.tsv` from the same day, broad 93.0% / 2.2%, lang 96.0% / 0.9%, by other rules than
the present file, whose dev score belongs to the first row. The words count as dev from now on.

What is left is emphasis spreading to a letter without a dot (`anẓar` anzˤarˤ), which the gold marks in some words only. No espeak voice.

Numbers: Wikipedia "Shilha language", section Numerals: Berber 1 to 19 (sin d mraw 12), Arabic tens with the Arabic unit first (xmsa w ɛcrin
25), miya, snat id miya 200, alf, sin walfiwn 2000. An older count by twenties (sin idaw ɛcrin 40) is in the Wiktionary number module and
Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Tachelhit".


## Known gaps

* The count by twenties (`sin idaw ɛcrin` 40, `kraḍ idaw ɛcrin` 60) is also in use and is not read out.
