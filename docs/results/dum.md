# Middle Dutch (`dum`)

Rule file `data/rules/dum.rules`. Literary Middle Dutch of Flanders and Brabant, 13th to 15th century. Vowels in open syllables are long
(`beter` bˈɛːtər, `maken` mˈaːkən), `ij` and `i` in open syllables [iː], `ae ee oo` aː eː oː, `oe` uə̯, `ie` iə̯, `uu ue u` yː, `sch` [sx], `g gh` [ɣ],
final -ch -c [x k], unstressed e [ə]. `sc` is [sx] before e and i (`scilde`), else [sk]; `oi oy` is a long o (`voir`).
Source: Wikipedia "Middle Dutch", section "Orthography", for `ae oi ui ij qu sc`
and s for z; the other values from general knowledge, checked against the dev part of dum_latn_broad and wikt_dum.

Numbers: the Wiktionary entries (een, twee, dri / drie … tien, twintich, dertich, seventich, tachtich, negentich, hondert, dusent) and the
descendants listed on the Wiktionary pages of the Proto-Germanic and Proto-West Germanic numerals (ellef, twalef, dertiene, viertien,
vijftien, seventien, neghentien); sestien is formed like them.

## Accuracy

Gold: WikiPron `dum_latn_broad` and Wiktionary `wikt_dum`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 159 | 82.4% | 4.8% | 93.7% | 1.6% |
| test (scored once) | 38 | 65.8% | 9.8% | 94.7% | 1.1% |

## Known gaps

* Sharp and soft long e and o (`eet` from ai or from ē) are not told apart.
* The spelling of `ue` and `oe` varies by region; `oe` is read [uə̯] everywhere.
* Clitic groups written as one word (`tleven`, `bestu`) are read as written.
