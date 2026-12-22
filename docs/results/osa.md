# Osage (`osa`)

Osage script (capitals, small letters, marks for nasal, high, long) and the Latin letters of the grammars. The gold is mostly letters, digraphs and marks; only a few words.

The high pitch is written ˈ and is marked only where the spelling has the accent. u is ʉ, e is ɛ, hp ht hk are ʰp ʰt ʰk.

Notation (`tools/collapse_osa.py`): pitch accents, ʉ/u, preaspirated or long stops, small x in pˣ kˣ.

Numbers: 1 to 10, round tens, 100, 1,000 are attested; the others are read digit by digit, zero as ðĩke "there is none" (ours).

Sources: Wikipedia (Osage language, Osage script), Omniglot number list. Further reading (not consulted): Quintero, Osage Grammar
(2004) and Osage Dictionary (2009).

## Scores

Gold: osa_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 91 | polyg2p | 39.6% / 34.7% | 98.9% / 0.6% |
| test | 20 | polyg2p | 25.0% / 45.5% | 100.0% / 0.0% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
