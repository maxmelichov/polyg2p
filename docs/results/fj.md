# Fijian (`fj`)

Rules in `data/rules/fj.rules`, the standard based on Bau. `b d q dr` are prenasalised (mb nd ŋɡ ɳɖ), `c` is ð, `g` ŋ, `v` β; `ti`, `di` are t͡ʃi, nd͡ʒi.
Stress on a long last vowel or a last diphthong, else on the penult.

Sources: Wikipedia "Fijian language"; numbers: Wiktionary, number list for Fijian; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy).

## Scores

Indicative only: under 50 Wiktionary entries.

`tools/eval_rules.py fj`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_fj.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| wikt_fj | dev (37) | polyg2p | 64.9% / 11.0% | 86.5% / 3.5% |
| wikt_fj | test (10) | polyg2p | 70.0% / 7.1% | 100.0% / 0.0% |

## Known gaps

* Vowel length is phonemic but not written in ordinary texts. 51 words have it from the Austronesian Comparative Dictionary and the Austronesian Basic Vocabulary Database (CC BY 4.0) (`tools/polynesian_marks.py`), in a text without any such mark only: `gā` "only", `cā`,
  `kākana`, `kemunī`, `lomālagi`; 41 of 2,063 words of the Universal Declaration of Human Rights change. Elsewhere it is missing, and with it the stress on long last vowels. `oqo` "this", `koya`,
  `voleka` stand with and without a long vowel in those lists and stay short. Of the gold two words change, `ga` now as in Wiktionary (ŋaː), `kemuni` with a long
  last vowel that Wiktionary does not have; the score is the same.
