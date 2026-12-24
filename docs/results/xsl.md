# Slavey (`xsl`)

Dene Dháh in the standard alphabet (ɂ, ddh tth tthʼ dental affricates, ə [e], e [ɛ]). Tones at the end of the syllable: ˥ where an acute is written, else ˩. l is ɮ.

Notation (`tools/collapse_xsl.py`): the narrow gold rounds velars before o u, fronts them before e i, writes h at the end of a syllable small, and adds a final ʔ to part of the words. Tones are compared, not dropped.

No numbers: no checked list above ten.

ǝ (the other code point of the letter) is read as ə. Sources: Wikipedia (Slavey language; French "Esclave (langue)").

## Scores

Gold: xsl_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 120 | polyg2p | 0.0% / 85.7% | 94.2% / 1.6% |
| test | 26 | polyg2p | 0.0% / 83.6% | 92.3% / 2.8% |

Digits are read in English; this is our choice, no source for the language says so.
