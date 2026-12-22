# Kaingang (`kgp`)

Wiesemann's spelling. á ʌ, é ɛ, ó ɔ, y ɨ, ỹ ʌ̃, g ŋ, s ʃ, f ɸ. Nasal consonants are kept nasal beside oral vowels (dialects have mb, bm). Stress on the last syllable (not in the gold).

Notation (`tools/collapse_kgp.py`): quality of nasal vowels, nasal j, r, atonic e/o.

No numbers: no list with a clear source.

Sources: Wikipedia (Kaingang language), Wiesemann 2002, Jolkesky 2009.

## Scores

Gold: kgp_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 81 | polyg2p | 80.2% / 6.0% | 87.7% / 3.4% |
| test | 25 | polyg2p | 68.0% / 16.3% | 88.0% / 8.1% |
