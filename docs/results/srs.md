# Tsuut'ina (`srs`)

Community spelling, tones only where accents are written (most texts have none). d g dz j dl plain, t k ts ch tł aspirated.

Notation (`tools/collapse_srs.py`): the gold leaves aspiration of affricates out in half of the entries, and has tones in a few whose headwords have none. It reads j as ʒ in several words; the letter table in Wikipedia has t͡ʃ, so we keep that.

Numbers: E.-D. Cook in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), to 100, 200 and 1000; the others digit by digit, 0 with the English word. é è ē are read as i, as Cook says.

Sources: Wikipedia (Tsuutʼina language; French "Tsuut'ina (langue)": the middle tone is the unmarked one).

## Scores

Gold: srs_latn_broad. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 113 | polyg2p | 64.6% / 8.6% | 92.0% / 2.1% |
| test | 24 | polyg2p | 54.2% / 11.9% | 91.7% / 2.8% |
