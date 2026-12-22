# Ido (`io`)

Rule file `data/rules/io.rules`, no lexicon. One letter, one sound; accent on the penult, on the last syllable of infinitives, with
`i u` before a vowel not counted. Numbers to 999,999,999,999.

Source: Wikipedia "Ido" (phonology and orthography after de Beaufront's grammar).

WikiPron `ido_latn_broad`; "lang" folds the choices the norm leaves to the speaker (`tools/collapse_io.py`: e/ɛ, o/ɔ, ks/ɡz, kw/kv,
ʒ/dʒ, r/ɾ).

| | n | polyg2p broad / lang | PER | espeak-ng `io` broad / lang | PER |
|---|---|---|---|---|---|
| dev (2026-12-22) | 5450 | 87.0% / 99.4% | 1.8% / 0.1% | 87.4% / 97.7% | 1.8% / 0.3% |
| test, scored once | 1365 | 86.7% / 99.6% | 1.9% / 0.1% | 87.3% / 97.8% | 1.8% / 0.3% |

On the uncollapsed score espeak-ng is 0.6 points ahead; those differences are the free variants above. The gold has no stress.

Scored once at commit 29a3e68. Changed since (dev 99.4% -> 99.4%): the stress of words whose only two vowels are i/u + vowel (dio, frua;
source: the accent rule in Wikipedia "Ido"), and unsourced words for `£` and `@` removed.
