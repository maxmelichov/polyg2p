# Ladino (`lad`)

Rule file `data/rules/lad.rules`: Judaeo-Spanish in the Latin spelling of *Aki Yerushalayim*, Istanbul reading; `ʃ ʒ d͡ʒ t͡ʃ z x v`, *ny* `ɲ`, stress on
the penult after a vowel, n, s, on the last syllable of nouns in *-ion -yon -zon -son*. Only the Latin alphabet is read.

Letter values checked with Spanish Wikipedia "Idioma judeoespañol" (letter table of *Aki Yerushalayim*) and against the dev part of lad_latn_broad and wikt_lad.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Ladino" (A. Quintana); milyones as in the Tatoeba sentences. 300 to 900 and the *i*
after a hundred or a thousand are formed by pattern.

## Score (WikiPron `lad_latn_broad` + Wiktionary `lad`, words in Latin letters only; espeak-ng has no voice for it)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 123 | 61.8% / 9.5% | 92.7% / 1.5% |
| test (once, 2026-12-22) | 31 | 61.3% / 10.2% | 93.5% / 1.1% |

The table was measured before the last-syllable stress of *-ion* and the numbers 16 and 21 to 29 were changed; the scores do not count stress, and the dev words of the
WikiPron list (103: 69.9% / 97.1%) come out the same before and after.

`tools/collapse_lad.py` folds spirant d (`ð`), the one or two r, x/ħ/h, nasality and open vowels, which only some transcriptions note.

## Known gaps

* Stress that the spelling hides: past *-o* (*kanto* "he sang"), Turkish and French loans in a vowel, the last-syllable stress of *tambien*, *despues*.
* h is `x`; in words from Spanish or French spelling (*hiba*) many say `h` or nothing. Several other Latin spellings exist.
* Nouns in *-on* after other consonants (*limon, perdon, balkon*) get penult stress.
