# Piedmontese (`pms`)

Rule file `data/rules/pms.rules`: the Turin-based koine in the Pacòt-Viglongo spelling. `u` o, `ɔ` ò, `y` u, `ø` eu, `ə` ë, `ŋ` for n at the end
of a syllable and for *n-*, final v `w`.

Sources: Wikipedia "Piedmontese language" (phonology, alphabet).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Piedmontese" (three lists), and the Wiktionary entries
(tërdes, quatòrdes, dissèt, stanta, eutsent); milion as in the Tatoeba sentences.

## Score (WikiPron `pms_latn_broad`; espeak-ng has no Piedmontese voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 730 | 90.4% / 2.0% | 93.6% / 1.1% |
| test (once, 2026-12-22) | 169 | 90.5% / 2.0% | 94.7% / 1.0% |

`tools/collapse_pms.py` folds allophones of a, i, u, y, the notation of r and of the glides.

## Known gaps

* e before the stress is `ɛ` before r, n, m + consonant; the gold is not consistent there.
* *esser, liber* without a written accent get final stress.
* The euphonic `ə` before consonant groups across words is read only where it is written.
