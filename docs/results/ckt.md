# Chukchi (`ckt`)

Rule file `data/rules/ckt.rules`. Standard Cyrillic: л, ԓ and ԯ are [ɬ], ъ and ʼ (and ь after л ч before a vowel) the glottal
stop, г [ɣ], в [w], ы [ə], ч [tɕ]. Men's pronunciation. Stress on the last syllable but one, moved left when that vowel is a schwa.
Sources: Wikipedia "Chukchi language" (after Dunn 1999). Gold: Wiktionary transcriptions (`wikt_ckt`), 33 usable words, so the
score is only indicative (`status = indicative`). espeak-ng has no Chukchi voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 26 | polyg2p | 69.2% | 5.6% | 69.2% | 5.6% |
| test (one look) | 7 | polyg2p | 57.1% | 12.8% | 57.1% | 12.8% |

Numbers up to 799, by twenties with 15 as a step and пароԓ "extra" at the end, from the table of Russian Wikipedia "Чукотский язык" (after
Скорик); 120, 140 and the like are added to the last hundred, which the table shows only for 700. From 800 on digit by digit. Known gaps: the final [kx] some entries write, stress stays
inside the stem in the language, the file does not know stems.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
