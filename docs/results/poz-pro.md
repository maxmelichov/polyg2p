# Proto-Malayo-Polynesian (`poz-pro`) and Proto-Austronesian (`map-pro`)

Rule files for R. Blust's notation, in which capitals are letters of their own (*R is not *r). Values after Blust,
*The Austronesian Languages* (2013). Stress on the penult, not on ə: an assumption, not measured. No numbers.

Gold for `poz-pro`: the IPA of the Wiktionary entries (kaikki.org, 246 words). It gives *q as q or ʔ, *R as r or ʀ and *z as
ɟʝ; `tools/collapse_poz_pro.py` folds those. The short list for `map-pro` is in
[ancient.md](ancient.md).

| 2026-12-22, `poz-pro` | dev (195) | test (51, indicative) |
|---|---|---|
| broad, word accuracy / PER | 84.1% / 4.5% | 76.5% / 6.3% |
| with the folds | 95.4% / 1.4% | 96.1% / 1.6% |
