# Piedmontese (`pms`)

Rule file `data/rules/pms.rules`: the Turin-based koine in the Pacòt-Viglongo spelling. `u` o, `ɔ` ò, `y` u, `ø` eu, `ə` ë, `ŋ` for n at the end
of a syllable and for *n-*, final v `w`.

The article `un` is əŋ, the number yŋ; a final `nn` is n.
Sources: Wikipedia "Piedmontese language" (phonology, alphabet); Italian Wikipedia "Lingua piemontese" (letters, accents, `un`, `nn`).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Piedmontese" (three lists), and the Wiktionary entries
(tërdes, quatòrdes, dissèt, stanta, eutsent); milion as in the Tatoeba sentences.

## Score (WikiPron `pms_latn_broad`; espeak-ng has no Piedmontese voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 730 | 90.5% / 2.0% | 93.7% / 1.1% |
| test (once, 2026-12-22) | 169 | 90.5% / 2.0% | 94.7% / 1.0% |

`tools/collapse_pms.py` folds allophones of a, i, u, y, the notation of r and of the glides.

## Known gaps

* e before the stress is `ɛ` before r, n, m + consonant; the gold is not consistent there.
* The Italian page gives open ɛ for every e in a closed syllable (`pento`); the gold has e there in most words (development part 85.8% against 90.5% broad
  with that rule), so only r, n, m + consonant open it.
* *esser, liber* without a written accent get final stress.
* The euphonic `ə` before consonant groups across words is read only where it is written.

## 2026-12-23

* *tërdes, sëddes* have the stress on ë. The bare word *un* is always read as the article.
* e in a closed syllable, looked at again: both examples of the Italian page (*pento, mercà*) have n or r after the e, where this file writes ɛ as well. In the development words e in a closed syllable is open in 63 of 70 before n and r, but closed in 25 of 26 before s and in 6 of 6 before l. The rule for every closed syllable stays out.
