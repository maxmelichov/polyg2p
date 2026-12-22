# Komi-Zyrian (`kv`)

Rule file `data/rules/kv.rules`. Variety: standard (Syktyvkar), 1938 Cyrillic spelling. ы is [ɯ], ӧ [ɘ], soft д т з с н л are
[ɟ c ʑ ɕ ɲ ʎ], в is [ʋ]. Stress is not distinctive; the file writes it on the first syllable.
Sources: Wikipedia "Komi language", Wiktionary number list, Chan, Numeral Systems (number words).
Gold: WikiPron `kpv_cyrl_broad`; no language fold (about 20 of its entries use another notation: ɨ, ə, tɕ as tsʲ). espeak-ng has
no Komi voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 724 | polyg2p | 95.2% | 1.9% | 95.2% | 1.9% |
| test (one look) | 187 | polyg2p | 95.2% | 2.5% | 95.2% | 2.5% |
