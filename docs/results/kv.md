# Komi-Zyrian (`kv`)

Rule file `data/rules/kv.rules`. Variety: standard (Syktyvkar), 1938 Cyrillic spelling. ы is [ɯ], ӧ [ɘ], soft д т з с н л are
[ɟ c ʑ ɕ ɲ ʎ], в is [ʋ]. Stress is not distinctive; the file writes it on the first syllable.
Sources: Wikipedia "Komi language", Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron `kpv_cyrl_broad`; `tools/collapse_kv.py` folds other letters for the same sounds (ɑ ɨ ə v, nʲ for ɲ). espeak-ng has
no Komi voice. All 2.6 points between the two dev scores are this fold (19 words written with other letters); no two sounds of the language fall together.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 724 | polyg2p | 95.2% | 1.9% | 97.8% | 0.7% |
| dev without the fold | 724 | polyg2p | 95.2% | 1.9% | 95.2% | 1.9% |
| test (one look) | 187 | polyg2p | 95.2% | 2.5% | 95.2% | 2.5% |

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
