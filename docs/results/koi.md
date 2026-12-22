# Komi-Permyak (`koi`)

Rule file `data/rules/koi.rules`, built on `kv.rules`. Variety: standard (Kudymkar), Cyrillic; ы is [ɨ].
Sources: Wikipedia "Komi-Permyak language" (after Batalova), Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron `koi_cyrl_broad` (small: treat the score as indicative); no language fold. espeak-ng has no Komi voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 169 | polyg2p | 97.0% | 1.1% | 97.0% | 1.1% |
| test (one look) | 60 | polyg2p | 93.3% | 2.6% | 93.3% | 2.6% |

Known gaps: stress falls on a stem syllable that is not written; the file writes it on the first syllable except in the
numerals куим, сизим, кыкьямыс.
