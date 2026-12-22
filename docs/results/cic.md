# Chickasaw (`cic`)

Munro & Willmond's spelling: doubled vowels long, underlined vowels nasal and long, lh ɬ, ꞌ the glottal stop. An acute gives the pitch accent and the stress; else a long vowel in one of the last two syllables, else the last vowel.

Notation (`tools/collapse_cic.py`): pitch accents of the gold that the headword does not have, ŋ before k.

Numbers: Munro & Willmond (pokkó'li toklo awa chaffa).

Sources: Wikipedia (Chickasaw language, vowels after Gordon, Munro & Ladefoged 2001), languagesandnumbers.com. Further reading (not
consulted): Munro & Willmond, Chickasaw: An Analytical Dictionary (1994). The automatic half-long vowels (pisali) are not written out.

## Scores

Gold: cic_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 325 | polyg2p | 82.5% / 2.6% | 95.7% / 0.7% |
| test | 69 | polyg2p | 78.3% / 4.2% | 92.8% / 1.8% |
