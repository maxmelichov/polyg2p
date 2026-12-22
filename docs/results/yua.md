# Yucatec Maya (`yua`)

INALI alphabet: a short, aa long low, áa long high, a'a rearticulated high; older letters (h, dz, tz, th, pp, c) are read as well. Tones are Chao letters at the end of the syllable (˥ high, ˩ low), short vowels have none. b is ɓ. Stress on the first long vowel, else on the last vowel.

Notation (`tools/collapse_yua.py`): the gold marks tones in three ways or not at all, so tones are removed on both sides in the last column; they follow directly from the spelling. The automatic glottal stop before a first vowel is ignored.

Numbers: the vigesimal school count (k'áal 20, bak 400, pik 8000). In daily speech numbers above four are mostly Spanish: a native speaker should say which one a TTS should use.

Sources: Wikipedia (Yucatec Maya language), Bricker et al. (Hocabá dictionary), INALI spelling norm 2014.

## Scores

Gold: yua_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 138 | polyg2p | 39.9% / 27.2% | 94.2% / 1.5% |
| test | 31 | polyg2p | 51.6% / 22.4% | 93.5% / 1.6% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
