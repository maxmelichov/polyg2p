# Hunsrik (`hrx`)

Rules in `data/rules/hrx.rules`: the German-based spellings of southern Brazil (Altenhofen; Boll). `b d g` are p t k, initial `p t k` have breath, d between vowels is a tap, r is
silent before most consonants, `ö ü` are e i. Numbers from 0 to millions (`finnef un zwanzich`).

**Score.** Reference: the English Wiktionary list (WikiPron `hrx_latn_broad`), development part (1631 words): **85.6%** of the
words, 3.8% phone errors with the folds of `tools/collapse_hrx.py`; 58.3% and 11.0% without them.

Stressed `ea` is [eːɐ] (`Weat`, `mea`, `Tea`): Altenhofen and others, "Fundamentos para uma escrita do Hunsrückisch falado no Brasil", Contingentia 2 (2007),
https://seer.ufrgs.br/index.php/contingentia/article/view/3867.

Sources: Wiktionary "Appendix:Hunsrik pronunciation" and its number list; Wikipedia "Hunsrik", "Standard German phonology" (stress of prefixes).

## Known gaps

* Portuguese words in -i (`Abakaschi`, `Quatti`) have the stress on the last syllable and are read with it on the first. -ie is always stressed, also in `Familie`.
* `oo` is read [oː], as in the word list (`Boot`, `Moos`); in the spelling of Altenhofen and others it is always the open [ɔː] (`Froo`, `Tooch`). The two spellings cannot be told apart by one word.
* Stress of loanwords that begin with a closed syllable (`Kontinent`), and the r of `Portugal`.
* The Portuguese-based spelling (Wiesemann) is not read.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **73.9%** of 371 words, 6.7% phone errors (without the folds of `tools/collapse_hrx.py`: 51.5%). That was before the changes below.

**2026-12-23.** Development figures in two parts: 74.3% to 83.0% on the two thirds whose errors were read, 75.0% to 83.5% on the rest. Both parts were scored while
the rules were tuned, so neither is an unseen figure; the fold is the same. Of the 287 wrong words read, about 120 had a loanword stressed on its first syllable: now the last long syllable (`Spitaal`, `Papier`, `Mikrofon`)
or the one before a double consonant and ə (`Bananne`, `Makacke`) has the stress when the first syllable is open, and the vowels before it are short.
Others: `o` before r is [ɔ] also when the r is silent (`Worte`), -est with [ʃt], `ng` before a full vowel [ŋk] (`Manga`), x as two consonants (`fixe`), the feminine -in
short (`Prinzessin`), `ie` long in later syllables, ə in `ellef`, a long vowel before the one
consonant of a monosyllable (`Schlof`, `Ruf`, `Reb`) and a short one before w (both in the table of the appendix). The rest are regularities of the word list that hold in both parts; the letter values follow the appendix.

Second round. Another third (558 words, drawn by another hash) was kept out of sight and scored once at the end: 81.5% to 83.2%; in the first round it had been scored with the
rest. On the words in sight 84.0% to 86.6%. After a review of the rules the third was scored again and is now a development figure: 83.3% (in sight 86.8%).
Loanwords have the stress on the last syllable in -ie -uh (`Monarkie`, `Mulunguh`), not in native compounds (`Handschuh`); on the one before it in -o -os -a, as Portuguese spells
(`Amigo`, `Terreno`), but earlier in -iko -ika (`Mexiko`); the open first vowel of a long loanword is short (`Maniok`, `Kilogramm`; a guess by the shape of the word: it also shortens `Abakus`, `monatlich`); -ente -enze with a full e; v is [v] after l r; -iv is long (`massiv`). In native words: the e between the
parts of a compound (`Krankehaus`), -ek -eb with ə (`Fallek`), -zen with a syllabic n (`sibzen`).
