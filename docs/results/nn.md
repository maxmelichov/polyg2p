# Norwegian Nynorsk (`nn`)

Rule file `data/rules/nn.rules`. Variety: Nynorsk read with the East Norwegian sound system, notation as in Bokmål
(`nb`): `ˈ` before the vowel, `ː` on vowels only, `ʈ ɖ ɳ ɭ ʂ` for r + dental, the two tone accents not marked.
Letter values written from general knowledge, no description opened; checked against the dev part of nno_latn_broad. Number words from
CLDR (Unicode licence). `[words]` holds about 480 frequent words the rules misread, with the readings of
NB Uttale (Språkbanken, National Library of Norway, CC0), for words that Nynorsk and Bokmål spell alike.

Development measure on running text (Tatoeba and Wikipedia, words that are also in NB Uttale, which is the source of
the word list, so this is not a held-out score): 81.0% of the tokens read exactly as NB Uttale does.

Numbers: Unicode CLDR (common/rbnf/nn.xml); milliardar as in the FLORES-200 sentences.

## Accuracy

Gold: WikiPron `nno_latn_broad`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 3074 | 24.6% | 29.7% | 61.0% | 10.9% |
| test (scored once) | 755 | 26.9% | 28.9% | 62.9% | 10.5% |

## Known gaps

* Status: indicative. The gold mixes dialects (Trøndelag, the west, the east) and transcribers; many of its words have
  readings nobody would use when reading Nynorsk aloud.
* Vowel length and stress inside compounds are guessed from the letters.
* Long o as [uː] or [oː], short o as [ɔ] or [ʊ], and stress in loans outside the listed endings are lexical.

## 2026-12-23

- `New York` is `njˈʉː jˈɔrk` (Store norske leksikon, New York).
