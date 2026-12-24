# Tarifit (`rif`)

Rule file `data/rules/rif.rules`: the Latin spelling (`ɣ ɛ x ḥ c`, `ř`, `ǧ č`, the older `ṯ ḏ ḵ`, and `gh` typed for `ɣ`) read as in Nador: `b d t` are `β ð θ`,
`r` at the end of a syllable is lost and colours the vowel (`adrar` ɛðɾa, `uyur` ʊjɔa), `a` is `ɛ`, `a` or `ɑ` by its neighbours. Numbers with
the Arabic words from three up, spelled as in the gold and Tatoeba where they occur there; teens and big numbers by the pattern.

Gold: Wiktionary (`wikt_rif`), one template for Nador, narrow. `tools/collapse_rif.py` folds its syllable dots, the emphasis it
writes on every consonant of a word, and one of two notations of the lost r.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 1,436 | 58.4% / 17.1% | 85.5% / 5.4% |
| **test** (first look) | 351 | 49.3% / 20.0% | **80.1% / 6.8%** |

The test words have a second row in `tests/locked/LOOKS.tsv` from the same day, broad 9.7% / 46.5%, lang 82.1% / 4.1%, by other rules than
the present file, whose dev score belongs to the first row. The words count as dev from now on.

Most of what is left is emphasis that the spelling does not show (`tamɣart` θɑmʁɑθ) and loans that keep `t d b`. No espeak voice.

Numbers: the Wiktionary number module for Tarifit (ḥiḍɛac 11, tenɛac 12, ɛicrin 20) and Chan's "Numeral Systems of the World's Languages"
(Numeralbank copy), "Tarifit" (M. Mourigh); large numbers by the pattern of the Arabic words.

