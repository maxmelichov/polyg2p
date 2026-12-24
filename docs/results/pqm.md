# Maliseet-Passamaquoddy (`pqm`)

Leavitt-Francis spelling: o ə, eh æ, c t͡ʃ, q kʷ. Obstruents are voiced when they only touch vowels, voiceless next to a consonant and after the initial apostrophe (a lost consonant). Pitch accent is distinctive but not written, so it is not marked.

Notation (`tools/collapse_pqm.py`): voicing as above, pitch and length marks of the narrow gold, h before a consonant, æ as the allophone of e.

Numbers: Leavitt-Francis forms ('qotinsk 10, 'qotatq 100, 'qotamqahk 1000).

Sources: Wikipedia (Malecite-Passamaquoddy language), number words: Wiktionary, number list for Malecite-Passamaquoddy, and
P. LeSourd in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy).

## Scores

Gold: pqm_latn_broad pqm_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 131 | polyg2p | 23.7% / 18.9% | 99.2% / 0.1% |
| test | 24 | polyg2p | 37.5% / 13.9% | 100.0% / 0.0% |
