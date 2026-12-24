# Pichi, Fernando Po Creole English (`fpe`)

Rules in `data/rules/fpe.rules`, the Krio-like spelling with tone marks of Yakpo's grammar. Acute = ˥, no mark or grave = ˩, after the vowel; `r` ʁ, `ch j sh ny` tʃ dʒ ʃ ɲ, `kp gb`.
Above ten the numbers are the Spanish ones, which all speakers use.

**Score.** Scored on the development part (words with sha256 % 5 != 0) of WikiPron `fpe_latn_broad` (English Wiktionary, CC BY-SA, evaluation only). 206 words: **100%**, 0.0% phone errors, no folds. The list follows the same spelling and the same grammar, so this shows that the letters are read, not more.

Sources: Kofi Yakpo, A grammar of Pichi (Language Science Press 2019, CC BY); Wikipedia "Pichinglis".

## Known gaps

* Text typed without tone marks is read low throughout.
* The j some speakers put in `sɔ́p`, `gál`, and the ɣ and ɾ for r, are not written.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **100.0%** of 55 words, 0.0% phone errors.

0 and the numbers above 10 are read in Spanish; this is our choice, no source for the language says so.
