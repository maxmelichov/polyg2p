# Fula (`ff`)

Rule file `data/rules/ff.rules`: Pulaar, Pular and Fulfulde in the Latin orthography. The spelling is phonemic: hooked letters are `ɓ ɗ ʔʲ`, doubled letters are long. In names `c` before a
consonant or at the end is `k` (`Arctic`), and `y` after a consonant is `i` when no vowel follows (`Perry`, `Gypsy`).

A word that is written with a vowel first begins with `ʔ` (`arde` `ʔarde`), and `nng nnj` are `ŋːɡ ɲːdʒ` (`janngude`). Source: decree 2005-988 on the spelling of
Pulaar, articles 3 and 6 (Journal officiel du Sénégal 6280, 27 May 2006, in French: vie-publique.sn). This came after the score below, which was not run again; the
word list writes the first `ʔ` only in part.

## Accuracy

**Score.** Reference: the ASJP lists (Wichmann et al. 2022, CC BY 4.0; they tell only seven vowels apart and write no length, tone or
glottalisation) with the spelling of Wiktionary (evaluation only), joined by meaning (`tools/concept_gold.py`), so some pairs are different
words or forms. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **75.0%** of 16 words, 12.3% phone errors (without
the folds of `tools/collapse_ff.py`: 12.5%). On the other 43 (development part): 62.8%. The ASJP lists are of several dialects, from Futa
Toro to Kano.

The rules follow the published letter table; the 997 FLORES-200 development sentences come out without a dropped or unknown letter.

## Known gaps

* The comma is the decimal sign (Unicode CLDR `ff`), so `7,000` in Nigerian text is read as a decimal.
* Dialects differ in the values of `c j` ([tʃ dʒ] or [c ɟ]); `tʃ dʒ` are written.
* Text in Adlam or Arabic script is not covered.
* Number words follow Chan's "Numeral Systems of the World's Languages" (Numeralbank copy, "Pulaar"; `cappanɗe`, `ujunaaje`), Pulaar Wikipedia (`teemedde`) and the CLDR rules (zero, million), which spell some of them differently.
