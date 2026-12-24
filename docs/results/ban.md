# Balinese (`ban`)

Rules in `data/rules/ban.rules`, Latin spelling with `é`. A last `a` is ə, `e` ə, `é` e; b d g are voiceless at the end of a syllable; stress on
the last syllable. Numbers are the traditional ones (`selikur`, `selaé`, `seket`, `satak`, `samas`, `domas`).

Sources: Wikipedia "Balinese language".

Numbers: Wikipedia "Balinese numerals" (selikur 21, selae 25, seket 50, satak 200, samas 400, domas 800) and the Wiktionary number module
(nem 6, amilyar 10⁹). Not checked by a native speaker.

## Scores

`tools/eval_rules.py ban`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_ban.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| ban_latn_broad | dev (238) | polyg2p | 90.3% / 2.4% | 94.5% / 1.2% |
| ban_latn_broad | test (61) | polyg2p | 88.5% / 2.7% | 93.4% / 1.7% |

## Known gaps

* The prefixes `ma-`, `pa-`, `da-` are often said with ə (`taruna` təruna); the spelling does not show it. Only `pang-`, `pany-`, `pam-`
  before a vowel in words of three or more syllables are read so (`pangawak` pəŋawak).
* Wikipedia (after Clynes 1995) gives a final `k` as a glottal stop in the lowland variety; the gold has k, which is kept.
* Texts that write `e` for `é` get ə. The Balinese script is not covered.
