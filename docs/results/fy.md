# West Frisian (`fy`)

Rule file `data/rules/fy.rules`. Variety: standard West Frisian on Clay Frisian basis, spelling of the Fryske Akademy.
`hawwe` `hˈavə`, `moanne` `mwˈanə` (breaking), `bern` `bˈɛn` (silent r). Letter values written from general knowledge,
no source opened; checked against the dev part of fry_latn_broad.

Numbers: UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy) and the Wiktionary translations of the English
number words: sechstich 60, tachtich 80, tûzen, miljoen, miljard.

## Accuracy

Gold: WikiPron `fry_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 884 | 77.8% | 5.7% | 77.8% | 5.7% |
| test (scored once) | 207 | 74.4% | 7.0% | 74.4% | 7.0% |

## Known gaps

* Breaking (`ea oa ie`) is decided by the following consonants; before suffixes it is lexical.
* `oe` [uə] or [u], `o` [o] or [ɔ], and `g` [ɡ] or [ɣ] inside words are lexical; the majority value is written.
* Pretonic vowels of loans are read full (`banaan`); nasal vowels before fricatives are written as vowel + n.
* Compounds are read as one word (no secondary stress, no devoicing at the seam).
