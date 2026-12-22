# Asturian (`ast`)

Rule file `data/rules/ast.rules`: the central standard of the Academia de la Llingua Asturiana. Phonemes: `b d ɡ` also where they are
spirants, `ŋ` for n at the end of a word and before a velar, `ʝ` for y, `ʎ` for ll, `ʦ` for the western *ḷḷ*, `h` for the eastern *ḥ*.

Letter values written from general knowledge, no source opened; checked against the dev part of ast_latn_broad and
ast_latn_narrow.

Numbers: the Wiktionary number module and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Asturian"; miles de
millones as in the FLORES-200 sentences.

## Score (WikiPron `ast_latn_broad` + `narrow`; espeak-ng has no Asturian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 3349 | 77.4% / 3.6% | 99.0% / 0.2% |
| test (once, 2026-12-22) | 822 | 75.1% / 3.8% | 99.1% / 0.1% |

The narrow file marks spirants, nasalised vowels and dental stops; `tools/collapse_ast.py` folds those allophones and the place of a nasal.
The spelling is close to the sound, and most gold entries look generated from it, so this is a check of the rules and not of the hard cases.

## Known gaps

* x is `ʃ`; the learned words with /ks/ (*próximu, sexual*) that some speakers use are not listed beyond *taxi, sexu*.
* Contracted clitic groups (*da-yoslo*) are read as separate words at the hyphen.
