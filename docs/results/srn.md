# Sranan Tongo (`srn`)

Rules in `data/rules/srn.rules`, the official spelling of 1986, with the Dutch-based letters (`oe tj dj sj nj`) read too. `ng` ŋ, `ty dy sy ny` tʃ dʒ ʃ ɲ, `w'w m'm` long consonants.
Stress on a final syllable in a nasal, else on the penult (`Sranán`, `bikási`).

**Score.** Scored on the development part (words with sha256 % 5 != 0) of WikiPron `srn_latn_broad` (English Wiktionary, CC BY-SA, evaluation only). 571 words: **91.8%** with the folds of `tools/collapse_srn.py`, 3.0% phone errors; 89.5% without.

`ng` is ŋɡ in *tinga, bongo, kanga*, and a million is *miryun*: *Woordenlijst Sranan-Nederlands* (Stichting Volkslectuur Suriname, 1995, in
Dutch), which also says that a last *n* only makes the vowel nasal (*man* [mã]); it is kept as n here.

Sources: Wikipedia "Sranan Tongo phonology and orthography"; APiCS Online, "Sranan" (Winford and Plag); numbers: Wikivoyage phrasebook.

## Known gaps

* Vowels dropped in speech (`pikin` pkin) and k g before e i as c ɟ are not written.
* In the Dutch-based spelling e and o stand for two vowels each; they are read e o.
* `koma` for the decimal separator is the Dutch word, no source.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **87.8%** of 131 words, 3.8% phone errors (without the folds of `tools/collapse_srn.py`: 84.0%).
