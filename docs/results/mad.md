# Madurese (`mad`)

Rules in `data/rules/mad.rules`, the 2008 spelling and older texts without `â`. `a` and `e` are ɤ and ɨ after voiced and aspirated consonants and
after l r s y w that follow a high vowel. `bh dh ḍh jh gh` are voiceless aspirated stops. 25 is `saghâmèʼ`.

**Score.** Reference: Wiktionary's transcriptions (evaluation only), the ASJP list (CC BY 4.0; no length, tone or aspiration) and ABVD (CC
BY 4.0) with Wiktionary's spelling, joined by meaning (`tools/concept_gold.py`), so some pairs are different words or forms. Only 15 words,
too few to keep some apart: all were seen while the rules were checked. 13 of the 15 are read as the reference has them after the folds of
`tools/collapse_mad.py`.

Sources: "Pedoman Umum Ejaan Bahasa Madura yang Disempurnakan" (Balai Bahasa Surabaya, 2012, https://repositori.kemdikbud.go.id/1673/: a and â by the consonant before, the letters, 25); Wikipedia "Madurese language"; E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), UniNum (Ritchie et al. 2019, CC BY 4.0; nol, juta), Madurese Wikipedia (saèket, sabidhâk).

## Scores

## Known gaps

* No source for the stress was at hand; it is put on the penult.
* Loans from Indonesian do not always raise the vowel.

2026-12-23: *a* after *ng* is `a` (*bunga* `bˈuŋa`, *manga*), as after the other nasals; the g of the digraph had been taken for a voiced stop.
