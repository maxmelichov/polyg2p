# Lakota (`lkt`)

Standard Lakota Orthography, also ƞ, n at the end of a syllable, ogonek vowels and the older dotted letters. Four stop rows: plain, aspirated, with velar friction (kȟ kx), ejective. ȟ χ, ǧ ʁ. An automatic ə stands in bl, gl, gm. The written accent gives the stress, else the second syllable.

Notation (`tools/collapse_lkt.py`): friction written ˣ, open e o, ə̃ for ã, length and pitch marks of single entries.

Numbers: Wiktionary, translations and category of Lakota numerals (wikčémna núŋpa aké waŋží), and Chan's "Numeral
Systems of the World's Languages" (Numeralbank copy), "Lakota" (B. Ingham), to 2000. No source was found for a word for a
million: from 1,000,000 on numbers are read in English.

Sources: Wikipedia (Lakota language), Wiktionary, Chan's number list. The test set is small (17 words).

## Scores

Gold: lkt_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 50 | polyg2p | 60.0% / 12.3% | 94.0% / 1.4% |
| test | 17 | polyg2p | 64.7% / 11.1% | 100.0% / 0.0% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
