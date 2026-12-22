# Limburgish (`li`)

Rule file `data/rules/li.rules`. Status: indicative. Models the Veldeke spelling (2003) with central and eastern
Limburg values: `sj` ʃ, `ao` ɔː, `ae` æː, `äö` œː, `oe` uː, `uu` yː, `tj dj nj lj` c ɟ ɲ ʎ, svarabhakti in `berg`
`bɛʁəx`, final devoicing. The Rhenish letters found in part of the gold (`sch ï ë ǫ e̩`) are read as well.
Letter values written from general knowledge, no source opened; checked against the dev part of lim_latn_broad.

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
  standard spelling these letters are [yː], [s], [ʏ], and the file follows the standard, so the score is a lower bound.
* Every town spells and speaks its own dialect; one value per letter is given.
