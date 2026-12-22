# Yucatec Maya (`yua`)

INALI alphabet: a short, aa long low, áa long high, a'a rearticulated high; older letters (h, dz, tz, th, pp, c) are read as well. Tones are Chao letters at the end of the syllable (˥ high, ˩ low), short vowels have none. b is ɓ. Stress on the first long vowel, else on the last vowel.

Notation (`tools/collapse_yua.py`): the gold marks tones in three ways or not at all, so tones are removed on both sides in the last column; they follow directly from the spelling. The automatic glottal stop before a first vowel is ignored.

Sources: Wikipedia (Yucatec Maya language).

Numbers: the vigesimal count of the Wiktionary number module: 21 to 39 count towards the next twenty (jun tu kaʼakʼáal 21), junbaakʼ 400,
junpiik 8000, junkʼalab 160,000, to 3,199,999; larger numbers are read digit by digit. In daily speech numbers above four are mostly
Spanish.

## Scores

Gold: yua_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 138 | polyg2p | 39.9% / 27.2% | 94.2% / 1.5% |
| test | 31 | polyg2p | 51.6% / 22.4% | 93.5% / 1.6% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).

## Known gaps

* In daily speech numbers above four are mostly Spanish: a native speaker should say which count to use.
