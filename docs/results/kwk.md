# Kwak'wala (`kwk`)

U'mista alphabet and NAPA letters. The gold is mostly single letters (a few words), so the score checks the letter table only. Stress is ours, from the published rule (first heavy syllable, else the last vowel) and is not measured.

Numbers: the list in Chan, Numeral Systems of the World's Languages ("Kwakiutl", P. J. Wilson 2009). It has 1 to 30, the tens, 100, 200, 1000 and 2000; the rest is built
from these words. No word for 0, and no classifiers.

Sources: Wikipedia (Kwakʼwala, stress after Zec 1994).

## Scores

Gold: kwk_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 90 | polyg2p | 95.6% / 3.6% | 98.9% / 0.7% |
| test | 26 | polyg2p | 100.0% / 0.0% | 100.0% / 0.0% |

0 is read in English; this is our choice, no source for the language says so.
