# Scottish Gaelic (`gd`, also `gla`)

Rule file `data/rules/gd.rules`, status *indicative*: the gold mixes dialects and notations without labels.

## Variety and notation

The Hebridean type: *b d g* are `p t̪ k` (no voice), *p t c* `pʰ t̪ʰ kʰ`, with a breath before
them inside a word (*cat* `kʰaht̪`, *mac* `maxk`); slender consonants `tʲ kʲ ʎ ɲ ɾʲ ʃ ç ʝ`; *sr* `s̪t̪ɾ`, *cn* `kʰɾ`, final *rt rd*
`rˠʃt̪`. Vowels are long or diphthongs before *ll nn m rr* at the end or before a consonant (*ceann* `kʲʰaun̪ˠ`, *trom* `t̪ʰɾɔum`).
Between *l n r* and *b f g m ch* the vowel is repeated (*dearg* `tʲɛɾɛk`). *bh mh dh gh th* are silent, vowels or
consonants by their place. The stress is on the first syllable; in words with a hyphen on the part after it (*an-diugh*).
Nasal vowels are not written.

Sources: Wikipedia "Scottish Gaelic orthography"; for the numbers Wiktionary (number list) and Wikipedia "Scottish Gaelic grammar".

## Accuracy (2026-12-22), WikiPron `gla_latn_broad`

Test = words with sha256 % 5 = 0, scored once. `lang` folds notation (`tools/collapse_gd.py`: nasal marks, `b̥ d̥ ɡ̊` = `p t k`,
`tʃ` = `tʲ`, `ʰ` or `h` before a stop, `ɪ` = `i`).

| set | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 2 980 | 44.1% / 20.2% | 59.4% / 12.8% |
| **test** | 740 | 38.6% / 22.0% | **56.1% / 13.6%** |

espeak-ng `gd` on the same test words: 27.2% / 27.0%; with its *p t k / b d g* converted to `pʰ tʰ kʰ / p t k`, 36.0% / 22.9% on dev.

## Known gaps

* The gold gives most words in one dialect only; `ə` or `a` in *-an*, `iə` or `ia`, `ɔ` or `ɤ` in *oi*, and *bh mh* between vowels
  differ from entry to entry.
* The words for lenited *l n r* (*mo leabhar*) are read as unlenited, except in the prepositions listed.
* *bh mh* between vowels are kept after *a e i* (*leabhar* is listed), dropped after *o u*.
* 1 to 19 have the counting particle (`a h-aon deug`), but not before a unit (`3 km`: `trì cilemeatair`). The traditional counting by twenties is not used; telephone-like and year readings are cardinal numbers.

## 2026-12-23

Development 59.4% → 61.9% (PER 12.8% → 12.0%); the third whose words were not looked at (its score was, when rules were chosen) 60.0% → 62.1%. The fold is unchanged. The test figure above was taken before these changes.

* *n* after *r* is the strong one (*càrn* `kʰaːrˠn̪ˠ`), before *s* the plain one; *rt* is `rˠʃt̪` before a vowel too; *c* after *r* has its breath inside a word (*marcachd* `maɾaxkəxk`).
* *r* after *t d s* at the beginning is the plain `ɾ`, slender vowel or not (*trì, dris, srian*: 17 of 19 words; Wikipedia writes *strì* with `ɾʲ`).
* Slender *dh gh* at the end are `j` after *à ò ù ao ua* (*bàidh, dòigh, laoidh*), silent after *è*.
* *-aid* has `ɪ` like other weak *ai*; the agents in *-adair* have `ɛ`; *oi* is `ɔ` before single *l r*; *àimh* is `aiv`; *th* after *ù ì* is silent; final *ia* and *ia* before *n* are `ia`.
* *beò* had two `j`; *bh* after *eu* was lost.

Sources: Wikipedia "Scottish Gaelic orthography" for *-rt, àimh, ai, ia*, silent *dh*; the others are regularities of the development words.

Tried and left out: `ua` before *m n* and `ɯ` for every *ui* before *m n s* (both in the source, both worse on the list), schwa in all plurals in *-annan*, `k` without breath before slender *l r*.
What is left: weak `a ə i ɛ` (18% of the errors by themselves), *th* between vowels, strong or plain *n l*, and words with several differences at once. Diminutive *-an* `an` and plural *-an* `ən` are spelled alike.
