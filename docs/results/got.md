# Gothic (`got`)

Rule file `data/rules/got.rules`. Biblical Gothic, written in the Gothic alphabet or in the usual transliteration
(þ ƕ q ei, with or without accents: `aí` ɛ, `ái` ɛː). `ai au` are [ɛ ɔ] before r h ƕ and [ɛː ɔː] elsewhere, `b d g` are
[β ð ɣ] after a vowel, `h` is [x] before a consonant and at the end, `gg gk` have ŋ, `q ƕ` are kʷ ʍ. Letter values: Ukrainian Wikipedia "Готська абетка"; checked against the dev part of got_goth_broad and got_goth_narrow.

Numbers: the Wiktionary number module and the Wiktionary entries: the attested numerals (11, 12, 14, 15, the tens, taihuntehund 100, twa
hunda 200, þusundi). 13 and 16 to 19 are not attested and are read digit by digit.

## Accuracy

Gold: WikiPron `got_goth_broad` and `got_goth_narrow`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 1467 | 80.2% | 3.3% | 93.7% | 1.2% |
| test (scored once) | 360 | 78.9% | 3.3% | 91.1% | 1.4% |

## Known gaps

* Long and short u and a are written alike; only the known stems (`brūþs`, `þūsundi`, `ūt`) are listed as contexts.
* Some editors read ai au as diphthongs [ai au] in stressed native syllables.
* 13 and 16 to 19 are not attested and are read digit by digit.
* Gothic numeral letters (·ƕ·) are read as letters of a word.

## 2026-12-23

Development figures in two parts: the errors were read in the first two thirds only (read / not read), but both parts were scored while the rules were tuned, so neither is an unseen figure. 93.2% / 91.6% to 93.9% / 91.6% by rules (the ending -āreis, `hauhjan` with a long vowel, `þus` with a short one; no such word is in the part not read), 94.4% / 92.2% with
the fold that takes `nn` and `nː` as one notation.
