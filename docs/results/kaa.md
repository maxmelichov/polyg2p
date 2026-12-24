# Karakalpak (`kaa`, Cyrillic `kaa-cyrl`)

Rule files `data/rules/kaa.rules` (Latin alphabet of 2016, and the apostrophe spellings of 1995-2009) and
`data/rules/kaa-cyrl.rules` (1957). Broad transcription: `æ œ y ɯ` for á ó ú ı, `q ɣ ŋ h x` for q ǵ ń h x, word-initial e o ó as
`je wo wœ`, final stress except before the negation.

**Indicative**: WikiPron has no list and Wiktionary (`wikt_kaa`, CC BY-SA, evaluation only) has 15 usable words. 2026-12-22, no fold:
dev 12 words 75.0% / 7.8% PER, test 3 words 66.7% / 12.5% PER, which decides nothing. `kaa-cyrl` is unmeasured. The two files were compared with the published letter table,
and about 90 Tatoeba sentences were read for dropped letters. espeak-ng has a `kaa` voice; it was not measured, because the packaged build lacks its dictionary.

A native speaker should check the glides of word-initial e o ó in loans (evro, okean).

`5-shi`, `6-shı` are ordinals whose ending is not read twice, and `XX ásir` has the ordinal (2026-12-23; the ordinals are the ones already in the rule file).

2026-12-23, `kaa-cyrl`: the ending of an ordinal is not read twice (`5-ши` besinʃˈi), and е after ъ ь is je (`съезд`).
