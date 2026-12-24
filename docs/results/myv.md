# Erzya (`myv`)

Rule file `data/rules/myv.rules`. Variety: standard literary Erzya, Cyrillic, phonemic; softness on dentals only, stress (not
distinctive) on the first syllable. `щ` is ɕ; с and з are soft before a soft н. Sources: Wikipedia "Erzya language" (after Rueter 2010),
Russian Wikipedia "Эрзянский язык" (after Feoktistov 1966), Chan, Numeral Systems.
Gold: WikiPron has no Erzya list. The evaluation uses the IPA of the English Wiktionary (kaikki.org extract of 2026-12-22,
CC BY-SA, evaluation only, not in the repository), 264 words without affixes and letter names, split like every other gold.
`tools/collapse_myv.py` folds transcriber differences: a/ɑ, e/ɛ, v/ʋ, tʃ/tɕ, softness of labials and velars. espeak-ng has no
Erzya voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev, 2026-12-23 | 203 | polyg2p | 73.4% | 6.7% | 93.6% | 1.4% |
| test (one look) | 61 | polyg2p | 60.7% | 9.2% | 80.3% | 4.3% |

The primary stress agrees with all 22 dev words that mark it. Known gap: `в` before a consonant and at the end is [u̯] for
part of the speakers, written v here.

The ones after a ten are written with it and have the endings of 11 to 19 (комсьвейкее 21; Russian Wikipedia after Feoktistov 1966, Rueter and
Honti in Chan); 2000 is кавто тёжа. Russian Wikipedia calls the stress free; the mark on the first syllable is a convention.
Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

The test line is the one look of 2026-12-22, before the changes of 2026-12-23.
