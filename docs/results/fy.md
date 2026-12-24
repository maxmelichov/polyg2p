# West Frisian (`fy`)

Rule file `data/rules/fy.rules`. Variety: standard West Frisian on Clay Frisian basis, spelling of the Fryske Akademy.
`hawwe` `hˈavə`, `moanne` `mwˈanə` (breaking), `bern` `bˈɛn` (silent r). Letter values checked against the dev part of
fry_latn_broad; breaking (*beam beammen, stien stiennen, hoed huodden*) and the silent r after Frisian Wikipedia "Frysk" and Wikipedia "West Frisian phonology".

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

## 2026-12-23

Development words 77.7% -> **80.3%**, PER 5.6% -> 4.9% (unseen third 77.1% -> 78.1%). A third of the development words was kept unseen while the rules were changed; the test part was not scored again.

* `tools/collapse_fy.py` is new and folds notation only: `u̯o u̯a` = `wo wa`, `ʋ` = `v`. The old rules have 78.8% with it, so 1.1 points of the gain are the fold.
* *r* stays after an unstressed schwa inside the word (*ûnderdûke*); *-sels* of the pronouns has `ɛ`; short *a* before the stressed syllable (*banaan*); no stress on *-end*.
* The second part of a compound keeps `ɡ` (*needgefal*, Wikipedia "West Frisian phonology").
* Left: `ɣ` or `ɡ`, `o` or `ɔ` inside words, vowels before the stress in loans, nasal vowels (*winsk*).

* *a* in *an-* before a vowel is short (*ananas, anas*); three development words, PER 4.9% -> 4.8%.
