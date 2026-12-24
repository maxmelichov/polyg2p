# Komi-Permyak (`koi`)

Rule file `data/rules/koi.rules`, built on `kv.rules`. Variety: standard (Kudymkar), Cyrillic; ы is [ɨ].
Sources: Wikipedia "Komi-Permyak language", Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron `koi_cyrl_broad` (small: treat the score as indicative); no language fold. espeak-ng has no Komi voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 169 | polyg2p | 97.0% | 1.1% | 97.0% | 1.1% |
| test (one look) | 60 | polyg2p | 93.3% | 2.6% | 93.3% | 2.6% |

Russian Wikipedia (after Лыткин 1962): voiceless consonants are voiced before voiced ones, с з are hushing before hushing consonants, hard
dentals soft before soft consonants; written inside the word only. Stress tells words apart (пы́ран "you enter", пыра́н "entrance").

Known gaps: stress falls on a stem syllable that is not written; the file writes it on the first syllable except in the
numerals куим, сизим, кыкьямыс.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

Number words are written without a hyphen (кыкдас), so that they have one stress.
