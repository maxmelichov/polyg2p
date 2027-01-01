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

- The dictionary is of 1921: newer loans and English words outside the built-in table have an old reading, a French one or come from the trees.
- The voice of 1921: `Chemie` with `ç`, `-ig` as `ɪç`, as in espeak-ng.
- The scorer folds vowel length, so a wrong length does not show in the first table. Of 5,934 frequent words 157 have a stressed vowel of
  another length than WikiPron, mostly loans and transcription habits (`kurz` `ʊɐ`).
- Single letters before a hyphen are not read as letter names (`T-Shirt`, `S-Bahn`), as before.
- Some misplaced rows are likely still there. The filter finds those that contradict the spelling, not a wrong length or stress.

## 2026-12-23

- `USA`, `AOK`, `IOK` are said by letters, also in compounds (`USA-Reise`; Duden [uːʔɛsˈʔaː]).

## Prefix verbs, seams, final -a (2026-12-23)

- Verbs of `über- unter- hinter- wider-` have the stress on the stem unless the stem is one that goes with a separable prefix of place (`untergehen`, `überkochen`); `um- durch-
  voll- wieder-` the reverse (`umgeben`, `wiederholen` are the listed cases). The sources describe the two kinds; which one is the default, and the lists of stems, are our own count. A participle without *ge-* is inseparable (`übernommen`), a form with *ge* or *zu* after the prefix is separable
  (`untergebracht`). German Wiktionary, "über-", "unter-", "hinter-", "wider-", "wieder-", "um-", "durch-"; German Wikipedia, "Partikelverb". Pairs such as `umfahren`, `umgehen`, `übersetzen` (ferry over) have one reading: `umgehen` is always the separable verb, also in `ein Verbot umgehen`, where it should have the stress on the stem.
- A word in capitals inside a sentence is a word when the list, the function words or a regular form of a listed verb has it (`Das ist IHR Problem`, `KOMMT`); other capitals are spelled (`ARD`, `USA`). `ALS`, `ISS`, `ALK`, `ERG`, `PLI` and `STAG` are always spelled there.
- A final *a* without stress is short (`Thema`, `Komma`, `Oma`, `Europa`); the source of 1921 writes a long one.
- The linking *s* after *-ung -heit -keit -schaft -ion -tät -ling -tum* closes the first part (`Ordnungs|amt`, `Qualitäts|anforderung`); a feminine in *-in* and a derivation in *-schaft -heit -los -bar*
  keep the reading of their base (`Linguistin`, `Schwangerschaft`); *-torin -sorin* have the stress on the *o* (`Direktorin`).
- A noun in *-ung* has the vowels and the stress of its listed verb (`Übernachtung`, `Überraschung`, `Verstopfung`), its plural those of the singular (`Kettenschaltungen`); so have a genitive in *-s*, a participle in *-end*, the past of verbs in
  *-eln -ern* and words with *un-* those of the listed word.
- *b d g* before a voiceless consonant are `p t k` at a seam too (`Südstaaten`, `Halbkreis`, `siebzig`; German Wikipedia, "Auslautverhärtung"); *st sp* after a prefix are `ʃt ʃp` (`Einsturz`); *n* before *k g*
  stays `n` at a seam (`einkaufen`, `Angabe`); `vierzig`, `vierzehn`, `Viertel` have a short vowel; *vor- hoch-* and `Fuß` a long one; `Anlage`, `Umfrage` have `ɡ`, not the French `ʒ`.
- The parts of a compound are themselves cut (`Zahnrad|bahnen`, `Schutz|gebiet`), so inner parts keep their long vowels and get a secondary stress.
- 65 lines of the built-in word table, written by hand, are everyday loans that came after the dictionary (`Job`, `Laptop`, `Manager`, `Software`, `Ski`, `Börse`, `Byte`); 37 of them are words of the scoring list. The commonest are also read as parts of a compound (`Jazzmusik`).
- `tools/collapse_de.py` folds `ŋ̍` with `n̩` (one ending, two places of the tongue).

Both parts are development figures: the second was not read, but every candidate rule was scored on it too.

| Development words | before | scoring fold only | now |
|---|---|---|---|
| 35,315, errors read | 86.83 % | 86.95 % | 88.92 % |
| 17,696, errors not read | 86.57 % | 86.72 % | 88.55 % |
| all 53,011 | 86.74 % | 86.87 % | 88.80 % |
| frequent words | 98.05 % | 98.08 % | 98.17 % |

The word list has no stress marks. The stress of 156 words with *über- unter- um-* and the like agrees with German Wiktionary in 99.0 % (102 read, 75.5 % before) and 94.4 % (54 not read, 77.8 % before).

## 2026-12-25: frequent words

- `werde`, `werden` have `eː`.

## 2027-01-01: words, short forms and loans

- 2,900 English words in German sounds (chosen by frequency, read by the rules of `src/english_in.rs`), abbreviations in small letters, Swiss *ss*.
- Main stress of loans, places, regions and prefix nouns; loans in *-isch*, *-ieren* and *-isieren* are no compounds and keep the reading of the word in their forms.
- 157 words rest on Wiktionary alone (`src/de/wiktionary_only.rs`).

WikiPron, development words (42,457; errors were read on these words, no locked test word was scored):

| | all words | weighted by frequency |
|---|---|---|
| before | 89.0% | 98.4% |
| now | 90.0% | 98.6% |
