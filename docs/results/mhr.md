# Meadow Mari (`mhr`, alias `chm`)

Rule file `data/rules/mhr.rules`. Variety: the Meadow/Eastern literary language, Cyrillic. ы is [ə], в [β], р [ɾ]; final and
pre-voiceless б д г are voiceless. Stress on the last full vowel, not counting a final е о ӧ; the particle влак and common
postpositions are unstressed.
Sources: Wikipedia "Mari language", Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron has no Mari list. The evaluation uses the IPA of the English Wiktionary (kaikki.org extract of 2026-12-22,
CC BY-SA, evaluation only, not in the repository), 755 words. `tools/collapse_mhr.py` folds β/v. espeak-ng has no Mari voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 605 | polyg2p | 81.0% | 3.8% | 94.4% | 1.1% |
| test (one look) | 150 | polyg2p | 81.3% | 3.4% | 92.0% | 1.4% |

The primary stress agrees with 90.9 % of the 559 dev words that mark it. Known gaps: the fricatives [ð ɣ] of native speech are
written d ɡ; exceptions to the stress rule and Russian loans are not listed.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

A hyphenated word is read as its parts, each with a stress, except Йошкар-Ола.
