# Muscogee (Creek) (`mus`)

Traditional spelling (v = short a, a long, e short i, ē long, r = ɬ, c = tʃ). Voicing of p t c k f s between vowels and after l m n w y, lax short vowels, q after o.

Stress: light and heavy feet from the left, the head of the last foot (from general knowledge, no source opened). On dev the accent of the gold is on the same syllable in 110 of 117 words. The lexical falling accent of numerals is written into the number words.

Notation (`tools/collapse_mus.py`): pitch accents are dropped; the gold writes length only under the accent. o is ambiguous for length and quality in the spelling (about a third of the errors).

Numbers to 999,999 (Loughridge & Hodge); zero is sēko "there is none" and is ours.

Sources: Wikipedia (Muscogee language), Omniglot number list. Further reading (not consulted): Martin, A Grammar of Creek (2011);
Martin & Mauldin, A Dictionary of Creek / Muskogee (2000).

## Scores

Gold: mus_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 117 | polyg2p | 0.0% / 20.3% | 92.3% / 1.4% |
| test | 36 | polyg2p | 0.0% / 21.4% | 91.7% / 1.4% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).
