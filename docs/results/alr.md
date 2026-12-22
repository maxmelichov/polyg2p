# Alutor (`alr`)

Rule file `data/rules/alr.rules`. Cyrillic as in the Alutor school books: вʼ [w], гʼ [ʕ], г [ɣ], ъ and ʔ [ʔ], ы [ə]. Phonemic,
doubled consonants written twice. Stress on the second syllable when it has a full vowel or is closed, otherwise on the first; two
syllables: on the first, unless it has a schwa and the second does not.
Sources: Chan, Numeral Systems (Kodzasov, Nagayama); letter values as in Koryak (Wikipedia). Gold: Wiktionary transcriptions
(`wikt_alr`); the stress rule was read off its dev part. espeak-ng has no Alutor voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 71 | polyg2p | 98.6% | 0.2% | 98.6% | 0.2% |
| test (one look) | 21 | polyg2p | 100.0% | 0.0% | 100.0% | 0.0% |

Stress on dev: 96.9 % of 64 words. The Russian words for 100 and 1000 are spelled here after the transcription in Chan.
