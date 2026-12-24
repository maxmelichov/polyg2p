# Nawat (Pipil) (`ppl`)

El Salvador, spelling of the revival movement (k, kw, w, tz, sh, ch, j = h); the older c / qu, cu, hu, z are read too, and o is u. n at the end of a word is ŋ. Penultimate stress. n before p is m, `nh` is ŋ between vowels. Numbers after King: by fives and twenties to 99, tzunti as 100; thousand, million and zero are Spanish.

Notation (`tools/collapse_ppl.py`): vowel length and the automatic glide in ia, ua, which the spelling never writes.

Sources: A. R. King, "Nawat grammar" (IRIN: sounds, spelling, stress, numerals); Spanish Wikipedia "Idioma náhuat"; checked against the dev part of ppl_latn_broad.

## Scores

Gold: ppl_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 151 | polyg2p | 64.9% / 7.3% | 98.0% / 0.4% |
| test | 34 | polyg2p | 67.6% / 8.9% | 85.3% / 3.4% |
