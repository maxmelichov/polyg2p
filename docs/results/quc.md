# K'iche' (`quc`)

ALMG alphabet, final stress. The spelling does not write vowel length; a e i o u are short, doubled vowels long, ä is ə.

Notation (`tools/collapse_quc.py`): the gold is a narrow transcription of a dialect with length: length, automatic aspiration and allophones of j, w, r are folded.

Numbers: the additive vigesimal count (juwinaq 20, k'al, q'o' 400, chuy 8000), built like the documented Kaqchikel one. A native speaker should check the forms above 100.

Sources: Wikipedia (Kʼicheʼ language, after Larsen 1988); number words from general knowledge. The test set is small (18 words).

## Scores

Gold: quc_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 55 | polyg2p | 5.5% / 56.1% | 94.5% / 1.0% |
| dev | 55 | espeak | 0.0% / 130.3% | 18.2% / 83.1% |
| test | 18 | polyg2p | 5.6% / 58.9% | 94.4% / 0.9% |
| test | 18 | espeak | 5.6% / 146.4% | 16.7% / 100.9% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
