# Medicine names in English

The spelling of a medicine name often does not give its sound: Xiidra is ZYE-druh, Wegovy wee-GOH-vee. Two files, both compiled into the
library, handle words that the English lexicon does not have (`src/en_medicine.rs`):

1. `data/en_medicine_names.tsv`: 1,615 brand and generic names with the pronunciation that the manufacturer prints on the US label (licence in `licenses/NOTICE`).
2. `data/en_medicine_stems.tsv`: 112 endings of generic names (-statin, -tinib, -umab, -oxetine). An ending has one reading and one place for
   the main stress, and the letters before it are read one by one. This also covers names that no list has yet.

A word of the lexicon keeps its reading. The British and other accents are made from the same reading.

When makers print a name differently, the number of syllables, the stress and every vowel are the ones that most makers print. Labels without capitals or marks give no stress. It then goes to the
last syllable but one when that is long, else to the one before; that is right for about two names in three.

## Accuracy

Names against the pronunciation printed on their label. "Fully right" is every phoneme and the main stress. Part of the reference comes from the same labels as the table, so the rows with the
table say how well the labels were converted; for a name that is not in the table expect the rows "endings alone".

| names | | n | fully right | main stress right | phoneme errors |
|---|---|---|---|---|---|
| names set apart while the rules were written, some looked at since | endings alone | 628 | 43.9% | 386 of 508 (76.0%) | 10.4% |
| | with the table | 628 | 96.2% | 504 of 509 (99.0%) | 0.8% |
| of these, generic names with a listed ending | endings alone | 73 | 78.1% | 68 of 70 (97.1%) | 1.9% |

## Known gaps

- Brand names without a printed pronunciation are read like any unknown word.
- These endings are not in the table: -ciclib, -parib, -gepant, -orexant, -sertib, -siran, -tecan, -penem, -caftor.
- About thirty names in the lexicon differ from the label (acyclovir, scopolamine, maleate).
- Makers disagree on the main stress of some sixty names (carvedilol, zolpidem, timolol, terbinafine); only the more frequent reading is given.
- Labels are American. A British reading of a generic name can differ in more than the accent (British aciclovir, paracetamol).
