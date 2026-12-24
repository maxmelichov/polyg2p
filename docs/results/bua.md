# Buryat (`bua`)

Rule file `data/rules/bua.rules`: literary Buryat (Khori base) in Cyrillic, vowel letters as in the Khalkha module (`ʊ u ɔ ɵ e`). The
file writes ай ой эй as `ɛː œː eː`, uvular `ɢ ʁ χ` in back words, final н as `ŋ`, final devoicing after the first
syllable, and the weight-based stress of the descriptions (last long vowel that is not final, else a final one, else the first).

Gold: WikiPron `bua_cyrl_broad` + `bua_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.


| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev, 2026-12-23 | 150 | 35.3% / 22.7% | 74.0% / 7.5% |
| test | 44 | 29.5% / 25.2% | 70.5% / 8.0% |

The fold is large (`tools/collapse_bua.py`), because half of the entries are very narrow. About a third of the gold is Russian
names and loans, whose stressed vowels are long in speech (полк `pɔːlk`); they are most of the errors.

The Buryat Wikipedia ("Буряад хэлэн", rules of 1962) says that the stressed vowel of a Russian loan is long, though only three loans write it so
(бааза, ээрэ, хоор). The file lengthens it where the ending tells the stress (-ика, -ци) and in words of one syllable with a letter of loans only
(к в ф ц ч щ).

Known gaps: the other loans; reduced short vowels after the first syllable are written in full.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

The test line is the one look of 2026-12-22, before the changes of 2026-12-23.

2026-12-23: `г` between back vowels is `ʁ` (яагааб `jaːʁaːp`; Poppe 1960, p. 11, in English Wikipedia "Buryat language"); a rule for it stood in the file but never applied. The word list writes `ɢ` in all nine development words concerned (сагаан, могой),
so the broad score falls from 38.0% / 21.7% to 35.3% / 22.7%; the fold counts the two as one.
