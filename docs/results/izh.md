# Ingrian (`izh`)

Rule file `data/rules/izh.rules`. Variety: the Soikkola dialect in the post-2005 spelling, phonemic: no quick-speech vowel
reduction, no half-voiced stops. The short geminates of the dialect (männöö, torrua) are written half-long, `nˑ`.
Sources: Wikipedia "Ingrian phonology", "Ingrian language"; numbers from Chan, Numeral Systems of the World's Languages.
Gold: WikiPron `izh_latn_broad`. The language fold (`tools/collapse_izh.py`) covers one thing: the nasal before p b m k g at
a compound seam, which the gold's own narrow list assimilates and its broad list does not. espeak-ng has no Ingrian voice.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 6320 | polyg2p | 95.3% | 0.9% | 96.5% | 0.7% |
| test (one look) | 1566 | polyg2p | 94.7% | 1.1% | 95.7% | 1.0% |

Known gaps: compound seams are not found (`rautaastava` is read with one long vowel), which geminates are long and which
short in Cia, Cua words is lexical, `lj` in Russian loans before a vowel (Kolja) is read l + j.
