# German (`de`): the wheel without `de.lex`

`de.lex` comes from Wiktionary (CC BY-SA) and is not in the wheel. Until this version the wheel read German by letter rules only. It now has
`de-vietor.lex` + `de.l2s` (2.3 MB), used when `de.lex` is absent; with `de.lex` nothing changes.

Source: "Viëtor 1921 - German pronunciation dictionary as open data" (https://github.com/CasparDavi/vietor-1921, CC0 1.0), an edition of
Wilhelm Viëtor, Deutsches Aussprachewörterbuch, 3rd edition revised by Ernst A. Meyer, Leipzig 1921. Its README says that the lines were
read from the scan by two language models and a Tesseract model, and marks doubtful rows. `tools/de_build_lex.py`

- rewrites the spelling to that of 1996 and the transcription to the notation of this module;
- drops rows whose transcription does not fit the spelling (rows of a neighbouring headword: `trat` with the sounds of `treu`), and takes the
  better of two rows for one headword (`Ost`, `Nord`);
- adds the regular inflected forms, and our own readings of 42 everyday words the source lacks (`Nacht`) or gives with a dated vowel
  (chosen by reading the errors on the development list below).

Order for a word: function words, numerals, listed word, separable prefix, compound of listed words, stem + ending, trees (`src/l2s.rs`).

## Word accuracy (2026-12-22)

WikiPron `deu_latn_broad` (CC BY-SA, scoring only), `tools/eval_acc.py de`, no `de.lex`. Development scores: errors were read on this list.

| set | n | before (rules) | after | espeak-ng 1.52 |
|---|---|---|---|---|
| all single words | 53,011 | 73.8% (PER 4.4%) | 86.7% (PER 2.2%) | 72.3% (PER 4.5%) |
| frequent words, frequency-weighted | 17,703 | 96.9% (PER 4.0%) | 98.0% (PER 1.9%) | 96.5% (PER 3.5%) |

Headwords of the source left out of the training (`--held 20`; development: the source filter was changed after an earlier run on them).
They come from the same dictionary, so they measure unseen words, not agreement with an independent source.

| set | n | before (rules) | after | espeak-ng 1.52 |
|---|---|---|---|---|
| left-out headwords | 1,735 | 69.7% (PER 6.1%) | 84.8% (PER 3.2%) | 76.4% (PER 4.9%) |
| the same, with primary stress and length | 1,735 | 51.0% | 73.1% | 57.9% |

No test split was scored for German.

## Gaps

- The dictionary is of 1921: newer loans and English words (`Budget`, `Service`, `Power`) have an old reading, a French one or come from the trees.
- The voice of 1921: `Chemie` with `ç`, `-ig` as `ɪç`, as in espeak-ng.
- `Garten` has a long vowel (an older entry of the built-in word table).
- The scorer folds vowel length, so a wrong length does not show in the first table. Of 5,934 frequent words 157 have a stressed vowel of
  another length than WikiPron, mostly loans and transcription habits (`kurz` `ʊɐ`).
- Single letters before a hyphen are not read as letter names (`T-Shirt`, `S-Bahn`), as before.
- Some misplaced rows are likely still there. The filter finds those that contradict the spelling, not a wrong length or stress.

## 2026-12-23

- `USA`, `AOK`, `IOK` are said by letters, also in compounds (`USA-Reise`; Duden [uːʔɛsˈʔaː]).
