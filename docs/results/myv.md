# Erzya (`myv`)

Rule file `data/rules/myv.rules`. Variety: standard literary Erzya, Cyrillic, phonemic; softness on dentals only, stress (not
distinctive) on the first syllable. Sources: Wikipedia "Erzya language" (after Rueter 2010), Chan, Numeral Systems.
Gold: WikiPron has no Erzya list. The evaluation uses the IPA of the English Wiktionary (kaikki.org extract of 2026-12-22,
CC BY-SA, evaluation only, not in the repository), 264 words without affixes and letter names, split like every other gold.
`tools/collapse_myv.py` folds transcriber differences: a/ɑ, e/ɛ, v/ʋ, tʃ/tɕ, softness of labials and velars. espeak-ng has no
Erzya voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 203 | polyg2p | 72.9% | 6.8% | 93.1% | 1.5% |
| test (one look) | 61 | polyg2p | 60.7% | 9.2% | 80.3% | 4.3% |

The primary stress agrees with all 22 dev words that mark it. Known gap: `в` before a consonant and at the end is [u̯] for
part of the speakers, written v here.
