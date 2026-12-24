# Limburgish (`li`)

Rule file `data/rules/li.rules`. Status: indicative. Models the Veldeke spelling (2003) with central and eastern
Limburg values: `sj` ʃ, `ao` ɔː, `ae` æː, `äö` œː, `oe` uː, `uu` yː, `tj dj nj lj` c ɟ ɲ ʎ, svarabhakti in `berg`
`bɛʁəx`, final devoicing. The Rhenish letters found in part of the gold (`sch ï ë ǫ e̩`) are read as well.
Letter values: the table in Dutch Wikipedia "Spelling 2003 voor de Limburgse dialecten" (`e` æ, `è` ɛ, `uë` yːə, `uè` yɛ),
checked against the dev part of lim_latn_broad.

Numbers: 0 to 100, 1000 and the powers of ten to 10¹¹ from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy);
200 to 999,999 by multiplication from the same words. Forms vary by town.

## Accuracy

Gold: WikiPron `lim_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 802 | 43.0% | 16.5% | 59.5% | 10.6% |
| test (scored once) | 187 | 52.4% | 12.7% | 66.3% | 8.4% |

## Known gaps

* Number words are those of one variety (*drei, neuge, teen*); others say *drie, nege, tien*.
* The two tone accents are not written in the spelling and are not given.
* Most of the gold is one contributor's own German-based spelling (`uu` is [uː], `s` is [z], `u` is [u]); in the
  standard spelling these letters are [yː], [s], [ʏ], and the file follows the standard, so the score is a lower bound. A word that shows this spelling by its letters is read by it (below).
* Every town spells and speaks its own dialect; one value per letter is given.

## 2026-12-23

Development words 59.5% -> **67.5%**, PER 10.6% -> 7.9% (unseen third 63.4% -> 67.6%); without folds 43.0% -> 48.5%. A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* A word with letters or groups that the Veldeke spelling does not have (`sch ü ǫ e̩ öë éï`, a doubled consonant at the end or before another) is in the Rhenish spelling: there `u uu` are `u uː`, `s` before a vowel `z`, `schw` `ʒw`. These values come from the development words, no description of that spelling was opened.
* The table of the 2003 spelling has `e` = æ everywhere (*bel*), not only before *l*. The list writes æ and ɛ side by side and the score is the same with either, with or without the fold; the table decides.
* `uë` is `yːə` and `uè` `yɛ` as in the table. The seen words have `uë` only in the Rhenish spelling (`uə`: *Ruë, Betuënong*), so this costs three words; they have no `uè`.
* An open vowel before *a o u* or before the stressed syllable is short (*banaan, gitaar*); a final one in a word of one syllable is long; the extra vowel also before *-ks* (*Kerkske*).
* The stress no longer falls on a final schwa (*water, winter, èlf*).
* Left: Rhenish words without a mark (*Huut, Sallem*), `ö` as `ø` or `œ` and `o` as `o` or `ɔ`, which the list gives both ways for one word.
