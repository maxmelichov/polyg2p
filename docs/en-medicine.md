# Medicine names in English

The spelling of a medicine name often does not give its sound: Xiidra is ZYE-druh, Wegovy wee-GOH-vee. Two files, both compiled into the
library, handle words that the English lexicon does not have (`src/en_medicine.rs`):

1. `data/en_medicine_names.tsv`: 1,615 brand and generic names with the pronunciation that the manufacturer prints on the US label.
2. `data/en_medicine_stems.tsv`: 112 endings of generic names (-statin, -tinib, -umab, -oxetine). An ending has one reading and one place for
   the main stress, and the letters before it are read one by one. This also covers names that no list has yet.

A word of the lexicon keeps its reading. The British and other accents are made from the same reading.

## The source

US drug labels, from openFDA. Its page on the data set names the licence "Public Domain and CC0"
([data](https://open.fda.gov/data/spl/), [terms](https://open.fda.gov/terms/)); the terms except "copies of copyrightable works made available to the
FDA by private entities", which "will be clearly marked", and the pages of the label data carried no such mark on 2026-12-23. Only names and
pronunciations are taken, no text of a label.

Labels print a name in two ways: with capitals (wee-GOH-vee), or with marks (`a tor″ va stat′ in`: ′ is the main stress, ″ the second).
`tools/en_medicine_labels.py` reads both, `tools/en_medicine.py` drops what does not fit the letters of the name and turns the rest into phonemes.
When makers print a name differently, the number of syllables, the stress and every vowel are the ones that most makers print; copies of one label
count once. An ending of the second file decides where the prints leave it open: as many makers for two places, or a vowel letter that may have
more than one sound.

What a respelling does not say: `a`, `e`, `i` and `o` in a weak syllable may be full or reduced, and labels without capitals or marks give no
stress. It then goes to the last syllable but one when that is long, else to the one before; that is right for about two names in three.

## Scores

A phoneme counts as right when the respelling allows it. "Fully right" is every phoneme and the main stress; "stress" only counts names whose label
marks it. The names set apart were chosen by a hash before any rule was written, but many of them have been looked at since, while the endings were
checked and the table was read. They are no clean test any more.

| names | | n | fully right | main stress right | phoneme errors |
|---|---|---|---|---|---|
| read while writing | before | 1,156 | 42.4% | 693 of 960 (72.2%) | 10.6% |
| | endings alone | 1,156 | 51.7% | 773 of 967 (79.9%) | 8.8% |
| | with the table | 1,156 | 95.1% | 965 of 974 (99.1%) | 1.1% |
| set apart, looked at since | before | 628 | 38.4% | 361 of 501 (72.1%) | 11.7% |
| | endings alone | 628 | 43.9% | 386 of 508 (76.0%) | 10.4% |
| | with the table | 628 | 96.2% | 504 of 509 (99.0%) | 0.8% |
| of these, generic names with a listed ending | before | 73 | 31.5% | 44 of 63 (69.8%) | 9.9% |
| | endings alone | 73 | 78.1% | 68 of 70 (97.1%) | 1.9% |

Part of the reference comes from the same prints as the table, so the rows with the table say how well the conversion works, not how well unknown
names are read. For a name that is not in the table, the rows "endings alone" are the ones to expect.

A second check without labels: 299 names with one of the endings that Wiktionary has (WikiPron US, used for scoring only, without stress): 21.1% right
before, 49.8% with the endings, phoneme error rate 15.6% and 6.5%. Most of what is left is `oʊ` against `ə` in weak syllables: labels print "oh" there.

## Known gaps

- Brand names without a printed pronunciation are read like any unknown word.
- Endings for which no label or Wiktionary entry was found are not in the table: -ciclib, -parib, -gepant, -orexant, -sertib, -siran, -tecan, -penem, -caftor.
- About thirty names in the lexicon differ from the label (acyclovir, scopolamine, maleate).
- Makers disagree on the main stress of some sixty names (carvedilol, zolpidem, timolol, terbinafine); only the more frequent reading is given.
- Labels are American. A British reading of a generic name can differ in more than the accent (British aciclovir, paracetamol).
