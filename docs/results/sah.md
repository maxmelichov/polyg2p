# Yakut (`sah`)

Rule file `data/rules/sah.rules`: standard Sakha in Cyrillic. Length and the diphthongs `ie yø ɯa uo` are in the spelling; дь нь =
`dʑ ɲ`, х ҕ = `χ ʁ`, р is `ɾ` and `r` at the end of a word, final stress.

Gold: WikiPron `sah_cyrl_broad` + `sah_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 238 | 39.1% / 25.4% | 81.1% / 4.5% |
| test | 53 | 34.0% / 29.6% | 75.5% / 5.8% |

The gold mixes notations (ч as tʃ, c, cç; дь as dʑ, ɟ, ɟʝ; х as χ or q); the fold is in `tools/collapse_sah.py`. Nearly all the
remaining errors are Russian loans and names, whose stressed vowel is long or a diphthong in speech (том `tuom`,
вирус `viːrus`); the spelling does not show the stress.

Known gaps: those loans; the nasal glide written й (айыы).
