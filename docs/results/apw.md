# Western Apache (`apw`)

San Carlos / White Mountain, built on `nv.rules` (same letters): acute = high tone, ogonek = nasal, doubled = long. h at the end of a syllable is x.

Notation (`tools/collapse_apw.py`): the gold mixes several narrow transcriptions, with tones as accents, as pitch numbers or absent, ejectives as t + ʔ, plain stops voiced or not. All tones are folded; they follow the accents of the spelling. The scores are indicative only: the entries disagree with each other.

Numbers: 0 to 10; larger ones digit by digit.

Sources: Wikipedia (Western Apache language). Further reading (not consulted): Bray, Western Apache-English Dictionary (1998); de
Reuse, A Practical Grammar of the San Carlos Apache Language (2006).

## Scores

Gold: apw_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 120 | polyg2p | 0.0% / 80.6% | 49.2% / 16.2% |
| test | 27 | polyg2p | 0.0% / 88.4% | 48.1% / 22.8% |
