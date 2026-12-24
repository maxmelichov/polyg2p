# Ayacucho Quechua (`quy`)

Chanka variety of Southern Quechua in the unified spelling. q is [χ] everywhere, no ejectives or aspirates, stops stay stops at the end of a syllable; i, u open to e, o next to q. Numbers as in Cusco.

Notation: part of the gold leaves the open vowels next to q out (`tools/collapse_quy.py`); e and o are not phonemes in the variety.

Sources: Wikipedia (Ayacucho Quechua, Help:IPA/Quechua). The test set is small (11 words): indicative only.

Numbers: Unicode CLDR (common/rbnf/qu.xml), Wikipedia "Southern Quechua", section Numbers, and the Wiktionary number module for Quechua.

## Scores

Gold: quy_wikt. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 47 | polyg2p | 29.8% / 17.9% | 97.9% / 0.4% |
| test | 11 | polyg2p | 45.5% / 18.9% | 72.7% / 5.7% |
| test | 11 | espeak | 27.3% / 34.0% | 45.5% / 17.0% |

`*_wikt` sets are transcriptions from the English Wiktionary (CC BY-SA, evaluation only, not in the repo).

2026-12-23: texts in the common Southern Quechua spelling write the ejectives and aspirates of Cusco; the file reads them plain, qh q' as χ (`llamk'ay ʎˈamkaj`, `utqha ˈutχa`; es.wikipedia.org "Quechua sureño", Escritura). The gold list was not at hand to score it again.
