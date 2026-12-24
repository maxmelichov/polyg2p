# Kalaallisut / West Greenlandic (`kl`)

Rule file `data/rules/kl.rules`. Variety: Nuuk, spelling of 1973; surface transcription. Vowels are [ɑ ɜ ɔ] before q and r, [y]
for i before p and m, [ʉ] for u between s t l n, [ə ɪ ʊ] elsewhere; `r` + consonant is a long consonant (`arpoq` [ɑppɔq]),
`ll` [ɬɬ], `t` before i [ts], b d g of loans [p t k]. Long consonants are written double. No stress mark: Greenlandic has no
word accent.
Sources: Wikipedia "Greenlandic phonology" (after Rischel, Fortescue, Bjørnum, Hagerup), CLDR rbnf for the numbers.
Gold: WikiPron `kal_latn_narrow`; `tools/collapse_kl.py` drops the mark ʶ of the gold (a written r that only colours the vowel).
The broad WikiPron list is phonemic (`arpoq` [arpuq]) and not used.
espeak-ng's voice `kl` writes near-phonemic symbols ([ʀ] in `arpoq`), so part of its error rate is notation.

| set | n | system | broad acc | broad PER | lang acc | lang PER |
|---|---|---|---|---|---|---|
| dev | 1190 | polyg2p | 93.6% | 1.4% | 99.1% | 0.1% |
| dev | 1190 | espeak | 0.8% | 51.5% | 0.8% | 51.1% |
| test (one look) | 271 | polyg2p | 93.7% | 1.3% | 98.5% | 0.2% |
| test (one look) | 271 | espeak | 0.7% | 50.6% | 0.7% | 50.3% |

Known gaps: school material in Danish (sumut.dk) says that only the numbers up to 12 are still used and the Danish names with *-i* follow
(*tretteni, fjorteni*); the file still counts with the old words, as CLDR does. Danish loans that keep a spoken r (`norskeq`), the spelling before 1973 (only ĸ and the accents are read).
