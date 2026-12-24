# Palauan (`pau`)

Rules in `data/rules/pau.rules`. `ch` is ʔ, `ng` ŋ, `ll` lː, `rr` r; `b` is p before a consonant and at the end, `d` ð. `e` is ɛ when stressed or
next to a vowel, else ə. The stress is not written: last syllable when it is long, a diphthong, or closed with another vowel than e; else
the penult, or a last e after a penult with e.

Sources: Wikipedia "Palauan language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy); tekinged.com, entries dart, telael, mang. No word for a million was found:
from 1,000,000 on the digits are read.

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
* The numbers are those of serial counting (`tang`, `erung`, `edei`, `euang`), with the short forms before `el` (`eru el dart`); the classes for people and long objects are not used.
* *me a* before a number in *e-* is said as one syllable (*merung*) in the source; here the words are read apart.
