# Friulian (`fur`)

Rule file `data/rules/fur.rules`: the official spelling (*Grafie uficial*), central common language. `c ɟ` for *cj gj*, `t͡ʃ` for *ç, ce, ci*, z `d͡z` at the
start and `t͡s` elsewhere, long stressed vowels where the circumflex is written, final n `ŋ`.

`r` is the tap ɾ, a stressed vowel before a final r is long, `i` between vowels silent (*ploie*), final *çs ts* `t͡s`, voicing before a voiced consonant (*tecnic*).

Sources: P. Roseano, "La pronuncia del friulano standard" (Ce Fastu? 86, 2010), the norm of X. Lamuela (1987); German Wikipedia "Furlanische Sprache".

Numbers: Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Friulian" (P. Benincà), and the Wiktionary entries;
21, 31 and so on end in a stressed *-ùn*. cutuardis, miliarts as in the FLORES-200 sentences. dusinte 200, tresinte 300 are not in these lists (Chan: doicent).

## Score (Wiktionary `fur`; espeak-ng has no Friulian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 148 | 83.1% / 4.3% | 85.8% / 3.7% |
| test (once, 2026-12-22) | 34 | 94.1% / 1.4% | 97.1% / 0.7% |

`tools/collapse_fur.py` folds glide notation (j/i, w/u) and r/ɾ. The rules taken from Roseano came after these scores; dev is now
61.5% / 10.6% broad and 84.5% / 4.0% lang (2026-12-23), measured again on these 148 words: Wiktionary writes r and shows no lengthening before a final r. Tap or trill is not scored, since the language has one r;
without the pair ɾ = r the lang score is 62.8% / 10.0%, so the pair only takes back our own change of the sign. The test line is from before.

## Known gaps

* dusinte, tresinte (200, 300) need a source; Chan's list has doicent.
* Open and closed stressed e, o are not written: open before a consonant group, in final syllables and in *-ele*; *bocje, meti* come out closed.
* z at the start is `d͡z`; before o, u it is `d͡ʒ` for many speakers (*zovin*).
