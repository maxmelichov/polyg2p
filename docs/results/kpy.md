# Koryak (`kpy`)

Rule file `data/rules/kpy.rules`. Chawchuven, standard Cyrillic: вʼ [w], гʼ [ʕ], в [ʋ], г [ɣ], ы [ə]. Surface transcription: a
glottal stop before a vowel at the start of a word and between vowels, а as [æ ɑ ɐ], и as [ɪ] before ŋ and at the end, у [ʊ],
final к [ʰk], doubled consonants long. Stress on the first of two syllables, on the last but one in
longer words (Жукова 1972, 1997, in Russian Wikipedia; the source names exceptions).
Sources: Wikipedia "Koryak language", Chan, Numeral Systems (Kodzasov, Dedyk).
Gold: Wiktionary transcriptions (`wikt_kpy`), narrow, no stress marks. espeak-ng has no Koryak voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 71 | polyg2p | 94.4% | 1.0% | 94.4% | 1.0% |
| test (one look) | 12 | polyg2p | 58.3% | 8.0% | 58.3% | 8.0% |

To check by a speaker: the place of the stress; the spelling of the Russian words for 100 (`ыстон`) and 1000 (`тытячан`), written
here after the transcription in Chan.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

The double м is long too (гыммо). The dev score was not taken again after that.

`н` before я ю ё is `ɲ`, as нь: the only palatal n in the sound table of the Russian Wikipedia ("Корякский язык"). Before и and е it is written `nʲ`.
