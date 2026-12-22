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
| **test** (one look) | 100 | 83.0% / 4.7% | **95.0% / 1.2%** |

What is left is emphasis spreading to a letter without a dot (`anẓar` anzˤarˤ), which the gold marks in some words only. No espeak voice.
