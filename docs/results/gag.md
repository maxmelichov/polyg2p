# Gagauz (`gag`)

Rule file `data/rules/gag.rules`: standard Gagauz, Latin alphabet of 1996. Double vowels are long; the file adds the glide of
word-initial e o ö ü (`je wo jø jy`), `c ɟ` for k g next to front vowels, `ɫ` in back words, final devoicing of b d c g, final stress
with question words on the first syllable.

There is no WikiPron list; the reference is Wiktionary (Wiktextract, CC BY-SA, evaluation only). The header names the shared list `wikt_gag`. 2026-12-22,
espeak-ng has no voice:

| set | n | polyg2p broad acc / PER | polyg2p lang acc / PER | stress |
|---|---|---|---|---|
| dev, 2026-12-23 | 428 | 61.9% / 9.5% | 92.1% / 1.8% | 91.3% of 367 |
| test, 2026-12-22, earlier stress rules | 97 | 60.8% / 9.6% | 93.8% / 1.2% | 88.0% of 75 |

The fold (`tools/collapse_gag.py`): ɾ/r, a/ɑ, ɯ/ɨ, ɫ/l, c/k, palatal colouring, and the glide of a word-initial vowel, which half of
the entries leave out.

Known gaps: the older Cyrillic spelling is not read. The stress of -masın, -maarım, -eerim and of the past -ydı stands before the
ending, by an article in Turkish (dergipark.org.tr 829452) and the Gagauz school grammar for grade 10; so does that of the negation written -me- (`gelmedi` ɟˈelmedi) and of its
-dilär, -yan. None of this is in the list: the dev figures are the same before and after
(92.5% and 91.8% were measured on an earlier copy of it).
