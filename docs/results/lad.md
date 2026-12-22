# Ladino (`lad`)

Rule file `data/rules/lad.rules`: Judaeo-Spanish in the Latin spelling of *Aki Yerushalayim*, Istanbul reading; `ʃ ʒ d͡ʒ t͡ʃ z x v`, *ny* `ɲ`, stress on
the penult after a vowel, n, s. The Hebrew alphabet is not read.

Letter values written from general knowledge, no description opened; checked against the dev part of lad_latn_broad and wikt_lad.
Number words: Omniglot "Ladino". Further reading (not consulted): Hualde and Saul, "Istanbul Judeo-Spanish" (JIPA 41, 2011); Harris,
*Death of a Language* (1994). No word list is shipped.

## Score (WikiPron `lad_latn_broad` + Wiktionary `lad`, words in Latin letters only; espeak-ng has no voice for it)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 123 | 61.8% / 9.5% | 92.7% / 1.5% |
| test (once, 2026-12-22) | 31 | 61.3% / 10.2% | 93.5% / 1.1% |

`tools/collapse_lad.py` folds spirant d (`ð`), the one or two r, x/ħ/h, nasality and open vowels, which only some transcriptions note.

## Known gaps

* Stress that the spelling hides: past *-o* (*kanto* "he sang"), Turkish and French loans in a vowel.
* h is `x`; in words from Spanish or French spelling (*hiba*) many say `h` or nothing. Several other Latin spellings exist.
