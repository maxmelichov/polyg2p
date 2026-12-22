# Proto-Malayo-Polynesian (`poz-pro`) and Proto-Austronesian (`map-pro`)

Rule files for R. Blust's notation, in which capitals are letters of their own (*R is not *r). Values: the tables
of [Proto-Malayo-Polynesian language](https://en.wikipedia.org/wiki/Proto-Malayo-Polynesian_language) (*c *z c͡ç ɟ͡ʝ, *r r, *R ʀ, *j ɡʲ) and
[Proto-Austronesian language](https://en.wikipedia.org/wiki/Proto-Austronesian_language) (Blust: *c *z tʃ dʒ, *r ɾ, *R r). Stress on the penult, not on ə: an assumption, not
measured; the second article calls its reconstruction questionable. No numbers.

Gold for `poz-pro`: the IPA of the Wiktionary entries (kaikki.org, 246 words). It gives *q as q or ʔ, *R as r or ʀ and *z as
ɟʝ; `tools/collapse_poz_pro.py` folds those. The short list for `map-pro` is in
[ancient.md](ancient.md).

| 2026-12-22, `poz-pro` | dev (195) | test (51, indicative) |
|---|---|---|
| broad, word accuracy / PER | 81.0% / 4.2% | 76.5% / 6.3% (older file) |
| with the folds | 95.9% / 1.2% | 96.1% / 1.6% (older file) |

The test part was scored once, at commit 9db4648, so **the test numbers describe the older file**. Changed since: *c *z are palatal affricates (were tʃ dʒ),
*r is r and *R is ʀ (were ɾ and r), after the table of the article; dev 84.1% / 4.5% -> 81.0% / 4.2% broad, 95.4% / 1.4% -> 95.9% / 1.2% with the
folds. espeak-ng has no voice for either language.
