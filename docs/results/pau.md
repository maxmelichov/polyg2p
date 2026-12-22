# Palauan (`pau`)

Rules in `data/rules/pau.rules`. `ch` is ʔ, `ng` ŋ, `ll` lː, `rr` r; `b` is p before a consonant and at the end, `d` ð. `e` is ɛ when stressed or
next to a vowel, else ə. The stress is not written: last syllable when it is long, a diphthong, or closed with another vowel than e; else
the penult, or a last e after a penult with e.

Sources: Wikipedia "Palauan language"; Omniglot, numbers in Palauan; tekinged.com, entries dart, telael, mang.

## Scores

Gold: Wiktionary transcriptions (15 test words: a rough figure).

`tools/eval_rules.py pau`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_pau.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_pau | dev (75) | polyg2p | 36.0% / 18.8% | 74.7% / 6.6% | 91.4% of 35 |
| wikt_pau | test (15) | polyg2p | 26.7% / 22.4% | 46.7% / 12.9% | 100.0% of 6 |

## Known gaps

* ɛ and ə in unstressed syllables follow no rule that the spelling shows; most remaining errors are this.
* The numbers are the forms for counting time and things (`eru el dart`), not the classes for people and long objects.
