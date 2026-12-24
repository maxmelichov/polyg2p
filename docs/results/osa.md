# Osage (`osa`)

Osage script (capitals, small letters, marks for nasal, high, long) and the Latin letters of the grammars. The gold is mostly letters, digraphs and marks; only a few words.

The high pitch is written ˈ and is marked only where the spelling has the accent. u is ʉ, e is ɛ, hp ht hk are ʰp ʰt ʰk.

Notation (`tools/collapse_osa.py`): pitch accents, ʉ/u, preaspirated or long stops, small x in pˣ kˣ.

Numbers: C. Quintero in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy) (1 to 29, round tens, 100, 200, 1,000, 2,000); 300 to 900 and 3,000 to 9,000 follow their pattern. No source shows how a rest
is joined to a hundred or a thousand: 101 to 199, 1,001 to 1,999, a thousand with a rest of 100 or more, and all from 10,000 on are read in English; zero as ðĩke "there is none" (ours).

Sources: Wikipedia (Osage language, Osage script), Chan's number list.

## Scores

Gold: osa_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 91 | polyg2p | 39.6% / 34.7% | 98.9% / 0.6% |
| test | 20 | polyg2p | 25.0% / 45.5% | 100.0% / 0.0% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).

The numbers without words here are read in English; this is our choice, no source for the language says so.
