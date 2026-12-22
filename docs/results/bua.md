# Buryat (`bua`)

Rule file `data/rules/bua.rules`: literary Buryat (Khori base) in Cyrillic, vowel letters as in the Khalkha module (`ʊ u ɔ ɵ e`). The
file writes ай ой эй as `ɛː œː eː`, uvular `ɢ ʁ χ` in back words, final н as `ŋ`, final devoicing after the first
syllable, and the weight-based stress of the descriptions (last long vowel that is not final, else a final one, else the first).

Gold: WikiPron `bua_cyrl_broad` + `bua_cyrl_narrow` (CC BY-SA, evaluation only), 2026-12-22. espeak-ng has no voice.


| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER |
|---|---|---|---|
| dev | 150 | 36.7% / 22.3% | 72.0% / 8.0% |
| test | 44 | 29.5% / 25.2% | 70.5% / 8.0% |

The fold is large (`tools/collapse_bua.py`), because half of the entries are very narrow. About a third of the gold is Russian
names and loans, whose stressed vowels are long in speech (полк `pɔːlk`); they are most of the errors.

Known gaps: those loans; reduced short vowels after the first syllable are written in full.
