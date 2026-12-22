# Gagauz (`gag`)

Rule file `data/rules/gag.rules`: standard Gagauz, Latin alphabet of 1996. Double vowels are long; the file adds the glide of
word-initial e o ö ü (`je wo jø jy`), `c ɟ` for k g next to front vowels, `ɫ` in back words, final devoicing of b d c g, final stress
with question words on the first syllable.

There is no WikiPron list; the reference is Wiktionary (Wiktextract, CC BY-SA, evaluation only). The header names the shared list `wikt_gag`. 2026-12-22,
espeak-ng has no voice:

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | stress |
|---|---|---|---|---|
| dev | 427 | 62.3% / 9.4% | 92.5% / 1.7% | 91.8% of 365 |
| test | 97 | 60.8% / 9.6% | 93.8% / 1.2% | 88.0% of 75 |

The fold (`tools/collapse_gag.py`): ɾ/r, a/ɑ, ɯ/ɨ, ɫ/l, c/k, palatal colouring, and the glide of a word-initial vowel, which half of
the entries leave out.

Known gaps: the older Cyrillic spelling is not read; negated verbs without a tense ending get final stress.
