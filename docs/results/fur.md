# Friulian (`fur`)

Rule file `data/rules/fur.rules`: the official spelling (*Grafie uficial*), central common language. `c ɟ` for *cj gj*, `t͡ʃ` for *ç, ce, ci*, z `d͡z` at the
start and `t͡s` elsewhere, long stressed vowels where the circumflex is written, final n `ŋ`.

Letter values written from general knowledge, no description opened; checked against the dev part of wikt_fur. Number words: Omniglot
"Friulian". Further reading (not consulted): Miotti, "Friulian" (JIPA 32, 2002); Vicario, *Lezioni di linguistica friulana*. No word
list is shipped.

## Score (Wiktionary `fur`; espeak-ng has no Friulian voice)

| split | words | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 148 | 83.1% / 4.3% | 85.8% / 3.7% |
| test (once, 2026-12-22) | 34 | 94.1% / 1.4% | 97.1% / 0.7% |

`tools/collapse_fur.py` folds glide notation (j/i, w/u) only.

## Known gaps

* Open and closed stressed e, o are not written: open before a consonant group, in final syllables and in *-ele*; *bocje, meti* come out closed.
* z at the start is `d͡z`; before o, u it is `d͡ʒ` for many speakers (*zovin*).
