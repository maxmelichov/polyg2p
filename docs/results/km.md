# Khmer (`km`)

Rust module `src/km.rs`: standard Khmer. The lexicon `data/km_lex.tsv` gives the reading and splits the text into words; other
words are read by rule (two consonant series, shifters, subscripts, short vowels, silent letters, Indic stacks). ៗ repeats
the word before it; both digit sets, numbers.

Notation: final ʔ for ក after a, ɑ, ɔ and the falling diphthongs, short diphthongs ĕə ŏə ŭə; no stress and no register mark.

## Accuracy

| set | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| WikiPron `khm_khmr_broad`, dev | 5 307 | 72.0% / 9.4% | 82.2% / 5.4% |
| WikiPron `khm_khmr_broad`, test | 1 321 | 70.5% / 10.3% | 80.8% / 5.9% |

espeak-ng has no Khmer voice. `lang` adds `tools/collapse_km.py`: the weak ʔ of a short open syllable inside a word, and ei =
eː. The test split was scored once. About 87% of the dev words are in the lexicon, which was made independently of the gold.

The rules alone, against the 62 089 words of the lexicon: 62.7% of the words exactly, PER 10.8% (56.4% and 13.1% before 2026-12-23). They were tuned
on the lexicon. The test split was scored before that change, which touches only words outside the lexicon.

The series of a syllable that begins with a sonorant follows the syllable before (ទំនាញសូរ): khmerspelling.wordpress.com, 11 to 13 September 2012, "វិធីអាន
និង ទំនាញសូរ" 1 to 3, after the grammar "ភាសាខ្មែរ", pp. 8-14: the ten letters ង ញ ណ ន ម យ រ ល វ ហ are drawn, the other 23 never; the last letter of the first part
of an Indic compound keeps its vowel (ពលកម្ម pŭəllĕəʔkam). Signs for foreign sounds ហ្គ ɡ, ហ្វ f: the list of the National Committee of 2008, the same site, 21 September 2012.

Word segmentation against the segmented sentences that come with the lexicon (2 906 sentences, the same source as the
lexicon, so not independent): boundary precision 0.997, recall 0.903, F1 0.948; compounds are kept whole more often.

## Text

A thousands sign may be the point (CLDR) or the comma (glibc `km_KH`): `7.000` and `7,000`; `3,14` is a decimal. Unit symbols in Latin letters
after a number (`5 km`) are the unit names of CLDR.

## Data and licence

`data/km_lex.tsv`: 62 089 words, 2.24 MB (0.54 MB gzipped), from Google's language resources, Copyright 2018 Google Inc.,
CC BY 4.0 (NOTICE); notation changed by `tools/km_lex.py`.

## Known gaps

* Words outside the lexicon: the unwritten vowels of Indic loans, and the series after a prefix in compounds that the spelling does not show.
* A name that is not in the lexicon can be cut into pieces.
* A Khmer word inside a text of another language loses its subscripts.

## 2026-12-23: faults of the text pass

។ល។ (and ៘) is said ល៉ៈ, "and so on" (Wiktionary). A list of numbers with spaces stays apart (`7 12 100 205`); `2 500` is one number.
