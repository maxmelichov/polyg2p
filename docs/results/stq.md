# Saterland Frisian (`stq`)

w after u is [w] (`Kiuwe`; German Wikipedia "Saterfriesische Sprache", after M. Fort).

Rule file `data/rules/stq.rules`. Seeltersk in the spelling of Marron C. Fort: accents tell long `íe úu` from short `ie uu`, `oa ää öä` are ɔː ɛː œː,
`ou au äi` diphthongs, `g` [ɣ], `w v` [v], `z s` [s], unstressed e [ə]. Stress on the first syllable, on the stem after be- fer- ou-.
Letter values: German Wikipedia "Saterfriesische Sprache" (after M. Fort); checked against the dev part of stq_latn_broad and
wikt_stq.

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Saterland Frisian" (M. C. Fort), to 2000; Million, Milliarde
as in the Saterland Frisian Wikipedia.

## Accuracy

Gold: WikiPron `stq_latn_broad` and Wiktionary `wikt_stq`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 666 | 93.8% | 1.3% | 93.8% | 1.3% |
| test (scored once) | 153 | 88.9% | 2.4% | 88.9% | 2.4% |

## Known gaps

* Texts without accents write long and short `ie` alike; they are read short.
* The half-long vowels [iˑ uˑ] before voiced consonants are not written.
* Vowel length in unstressed syllables of loans (`Kalänner`, `Coronavirus`) follows the open-syllable rule.
