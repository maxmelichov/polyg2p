# Isthmus Nahuatl (Mecayapan) (`nhx`)

SIL spelling: an underlined vowel is long, ꞌ the glottal stop, j [h], old tl = t. Penultimate stress unless an accent is written; i before another vowel is a glide.

Notation: the gold leaves the place of n before k out (`tools/collapse_nhx.py`).

No numbers: above the first few the variety uses Spanish ones.

Letter values written from general knowledge, no source opened; checked against the dev part of nhx_latn_broad.

## Scores

Gold: nhx_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 115 | polyg2p | 94.8% / 0.9% | 97.4% / 0.5% |
| test | 30 | polyg2p | 96.7% / 0.5% | 100.0% / 0.0% |
