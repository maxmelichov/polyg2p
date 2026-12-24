# Asturian (`ast`)

Rule file `data/rules/ast.rules`: the central standard of the Academia de la Llingua Asturiana. Phonemes: `b d ɡ` also where they are
spirants, `ŋ` for n at the end of a word and before a velar, `ʝ` for y, `ʎ` for ll, `ʦ` for the western *ḷḷ*, `h` for the eastern *ḥ*.

Source of the letter values and of the written accent: Academia de la Llingua Asturiana, [Normes ortográfiques](https://alladixital.org/wp-content/uploads/2022/08/Normes-Ortografiques-8a-edicion-FINAL.pdf), 8th
edition (2021), chapter 1. All its letters and digraphs were compared with the file and agree; new from it are the spellings with a point (`l.lobu`, `h.ou`) and
the western `yy`. Final n as ŋ is from Wikipedia "Asturian language"; the glides follow the dev part of ast_latn_broad and
ast_latn_narrow.

Numbers: the Wiktionary number module and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Asturian"; miles de
millones as in the FLORES-200 sentences.

Final unaccented *-iu* is `ju` (*cambiu, espaciu*; *fríu* carries an accent), as the gold has it in *espaciu, edificiu, craniu*.
Ordinals (*1.ª, 15.º*) are from the same Wiktionary module, a bare º above ten (*30º*) is a degree sign and leaves the cardinal; Roman numerals of two letters and more are numbers.

## Score (WikiPron `ast_latn_broad` + `narrow`; espeak-ng has no Asturian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 3349 | 79.2% / 3.1% | 99.0% / 0.2% |
| test (once, 2026-12-22) | 822 | 75.1% / 3.8% | 99.1% / 0.1% |

The narrow file marks spirants, nasalised vowels and dental stops; `tools/collapse_ast.py` folds those allophones and the place of a nasal.
The spelling is close to the sound, and most gold entries look generated from it, so this is a check of the rules and not of the hard cases.

## Known gaps

* x is `ʃ`; the learned words with /ks/ (*próximu, sexual*) that some speakers use are not listed beyond *taxi, sexu*.
* Contracted clitic groups (*da-yoslo*) are read as separate words at the hyphen.
