# Quechua, Cusco-Collao (`qu`)

Southern Quechua in the unified three-vowel spelling, with ejectives (p' t' ch' k' q') and aspirates (ph th chh kh qh). The five-vowel Cusco spelling is read too.

The rules add what the spelling leaves out: i, u open to e, o next to q and across n, r, l, ll; stops at the end of a syllable become fricatives (llaqta ʎˈaχta, pachak pˈat͡ʃax, qhichwa qʰˈeswa); the progressive -chka- is [ʃa]; the place of nasals. Stress on the second-to-last syllable, or where an accent is written.

Notation: plain i u a e o; the gold writes the exact allophones ɪ ʊ ɑ ɛ ɔ (`tools/collapse_qu.py`).

Sources: Wikipedia (Cusco Quechua, Southern Quechua, Help:IPA/Quechua), Unicode CLDR. Numbers from the common Southern Quechua counting with -yuq / -niyuq.

Known gaps: Cusco aspiration and ejection vary by speaker and are read as spelled. The test set is small (16 words): indicative only.

## Scores

Gold: quz_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 59 | polyg2p | 16.9% / 24.5% | 81.4% / 4.1% |
| test | 16 | polyg2p | 25.0% / 24.4% | 56.2% / 11.0% |
| test | 16 | espeak | 6.2% / 46.3% | 12.5% / 34.1% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).

2026-12-23: the plural `-nchik` is -nchis (`ñuqanchik ɲoqˈant͡ʃis`; es.wikipedia.org "Quechua sureño", Escritura). The gold list was not at hand to score it again. Bolivian text (`qu-bo`) goes to `quh`.
