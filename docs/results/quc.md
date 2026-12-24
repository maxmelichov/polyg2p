# K'iche' (`quc`)

ALMG alphabet, final stress. The spelling does not write vowel length; a e i o u are short, doubled vowels long, ä is ə.

Notation (`tools/collapse_quc.py`): the gold is a narrow transcription of a dialect with length: length, automatic aspiration and allophones of j, w, r are folded.

Sources: Wikipedia (Kʼicheʼ language, after Larsen 1988). The test set is small (18 words).

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "K'iche" (R. Barrett): the additive count by twenties
(juwinaq jun 21, jokʼal 100), -qʼobʼ 400, to 7,999; larger numbers are read digit by digit. 40 `kawinaq`, 80 `jumuchʼ` and the twenties from 200
to 380 (`lajkʼal`) follow the Academia de Lenguas Mayas de Guatemala, "Gramática normativa del idioma K'iche'" (almg.org.gt), which writes 400 `juq'o`.

## Scores

Gold: quc_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 55 | polyg2p | 5.5% / 56.1% | 94.5% / 1.0% |
| dev | 55 | espeak | 0.0% / 130.3% | 18.2% / 83.1% |
| test | 18 | polyg2p | 5.6% / 58.9% | 94.4% / 0.9% |
| test | 18 | espeak | 5.6% / 146.4% | 16.7% / 100.9% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).

The relaxed vowels ä ë ï ö ü are ə ɛ ɪ ɔ ʊ (E. Wood, slides in Spanish, 2025, with spelling and IPA).

## Known gaps

* The forms above 100 need a native speaker's check.
