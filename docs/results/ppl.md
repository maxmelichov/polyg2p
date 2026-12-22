# Nawat (Pipil) (`ppl`)

El Salvador, spelling of the revival movement (k, kw, w, tz, sh, ch, j = h); the older c / qu, cu, hu, z are read too, and o is u. n at the end of a word is ŋ. Penultimate stress. No numbers above 20 in general use, so none are read.

Notation (`tools/collapse_ppl.py`): vowel length and the automatic glide in ia, ua, which the spelling never writes.

Letter values written from general knowledge, no source opened; checked against the dev part of ppl_latn_broad. Further reading (not
consulted): Campbell, The Pipil Language of El Salvador (1985).

## Scores

Gold: ppl_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 151 | polyg2p | 64.9% / 7.4% | 97.4% / 0.5% |
| test | 34 | polyg2p | 67.6% / 8.9% | 85.3% / 3.4% |
