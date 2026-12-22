# Faroese (`fo`, also `fao`)

Rule file `data/rules/fo.rules`, status *indicative*: Faroese has no spoken standard and the gold is small and mixed.

## Variety and notation

Tórshavn and the central islands, with full endings (`-ur` `ʊɹ`, `-ir` `ɪɹ`). Every stressed vowel letter has a long and a
short sound (*a* `ɛaː`/`a`, *á* `ɔaː`/`ɔ`, *ó* `ɔuː`/`œ`, *ú* `ʉuː`/`ʏ`, *í ý* `ʊiː`/`ʊi`, *ei* `aiː`/`ai`, *ey* `ɛiː`/`ɛ`); the
consonants after it decide. *ð g* between vowels are `j w v` or silent, *ógv úgv* `ɛkv ɪkv`, *ggj* `tʃː`, *ll* `tl`, *rn* `tn`, *hv*
`kʰv`; *b d g* are `p t k`, *p t k* are aspirated at the beginning, *pp tt kk* `ʰpː ʰtː ʰkː`; `l̥ m̥ n̥ ɹ̥` before *p t k*.
The boundary of a compound is found from short lists of frequent second members and prefixes, written for this file.

Sources: Wikipedia "Faroese orthography", "Faroese phonology". Numbers: Omniglot "Numbers in Faroese" (units first: *ein og tjúgu*);
CLDR's Faroese rules put the ten first and were not used. Further reading (not consulted): H. Þráinsson et al., *Faroese: An Overview
and Reference Grammar* (2004); K. Árnason, *The Phonology of Icelandic and Faroese* (2011).

## Accuracy (2026-12-22), WikiPron `fao_latn_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds notation (`tools/collapse_fo.py`: `ɑ` = `a`, the r letters, the
voiceless ring, tense or lax letter of the same vowel).

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 2 320 | 54.8% / 12.6% | 64.1% / 9.4% |
| **test** | 637 | 53.8% / 12.4% | **64.5% / 9.3%** |

espeak-ng lists a `fo` voice, but the packaged data (espeakng-loader) has no Faroese dictionary, so it was not measured.

## Known gaps

* *Føroyar* is read `fœɹjaɹ`; it should have the long `føːɹjaɹ` (found after the test run, not changed).
* Compounds whose parts are not in the lists lose the long vowel of *a i u* in the second part (*búskapur*, *biltúrur*).
* Loans keep the native rules: stress on the first syllable, *a* `ɛaː` (*kanin, japanskur*).
* The glide between *a* and *a* (*baða, dagar*) is not written; many speakers have `j` or `v`.
