# Cherokee (`chr`)

Oklahoma Cherokee in the syllabary. The script writes neither vowel length, tone, the glottal stop, most h, nor aspiration outside ga/ka, da/ta, de/te, di/ti, dla/tla. The output is the segments the letters show, with the plain value where a letter stands for two, and ʔ between two vowel letters. That is a rough reading: length and tone need a dictionary (Feeling 1975 is not free).

Notation (`tools/collapse_chr.py`): length, tone, nasality of final vowels, h, aspiration, and voicing of the single plain series are folded, because the syllabary does not write them. The last column is therefore a score for the consonant and vowel letters only.

Numbers: Unicode CLDR rbnf (Unicode licence).

Sources: Wikipedia (Cherokee language, Cherokee syllabary), Montgomery-Anderson 2015, Uchihara 2016. The espeak voice reads the syllabary letters by other names, none of its words match.

## Scores

Gold: chr_cher_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 140 | polyg2p | 39.3% / 42.8% | 83.6% / 7.0% |
| dev | 140 | espeak | 0.0% / 102.9% | 0.0% / 102.7% |
| test | 33 | polyg2p | 36.4% / 49.0% | 78.8% / 7.5% |
| test | 33 | espeak | 0.0% / 100.0% | 0.0% / 100.0% |
