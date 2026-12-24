# Isthmus Nahuatl (Mecayapan) (`nhx`)

SIL spelling: an underlined vowel is long, ꞌ the glottal stop, j [h], old tl = t. Stress on the last syllable but one, on the last in words that end in l or r, or on a written accent; i before another vowel is a glide.

Notation: the gold leaves the place of n before k out (`tools/collapse_nhx.py`).

Numbers: 1 to 5 are native, from 6 on speakers use Spanish words (C. Hurst in Chan's list).

Sources: Wikipedia "Isthmus Nahuatl" (letters with sounds, stress); Spanish Wikipedia "Náhuatl del Istmo"; checked against the dev part of nhx_latn_broad.

## Scores

Gold: nhx_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 115 | polyg2p | 94.8% / 0.9% | 97.4% / 0.5% |
| test | 30 | polyg2p | 96.7% / 0.5% | 100.0% / 0.0% |
