# Old High German (`goh`)

Rule file `data/rules/goh.rules`. Old High German of the 9th century, normalised (â ê î ô û or macrons) or manuscript spelling.
Marked length is read; without marks the long vowels come from contexts and from a list of stems and endings that are always long
(`min` mˈiːn, `zit` t͡sˈiːt, `hus` hˈuːs, verbs in -ōn). `z` is [t͡s] at the start and after a consonant and [s] after a vowel, `e` is [e]
before i or j (umlaut), [ɛ] elsewhere, `uu` is w, `dh th` ð θ. Letter values compared with German Wikipedia "Althochdeutsche Sprache" (it writes ei ou [ɛɪ̯ ɔʊ̯], the word list ei̯ ou̯, kept here); checked against the dev part of goh_latn_broad and wikt_goh.

Numbers: the Wiktionary entries (ein … zwelif, zweinzug, niunzug, hunt, dūsunt), the descendants listed on the Wiktionary pages of the
Proto-Germanic and Proto-West Germanic numerals (drīzehan, fiorzehan, sehszug) and the etymologies of the German tens there (fiorzug,
sibunzug, ahtozug); inti between the parts by the pattern of the later language.

## Accuracy

Gold: WikiPron `goh_latn_broad` and Wiktionary `wikt_goh`, split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 266 | 87.2% | 3.3% | 88.7% | 2.8% |
| test (scored once) | 50 | 76.0% | 7.3% | 76.0% | 6.9% |

## Known gaps

* Vowel length in unnormalised manuscripts is only partly recovered (`fiant`, `ezzen` with -ēn).
* `ch-` at the start is one value [k͡x] (Upper German); Franconian has [k].
* Old Low German `t` for `z` in the Hildebrandslied is read as written.

2026-12-23: no rule changed. `kk` and `kː` are one notation in the fold (88.0% without it). The word list was read again and has more words than before. The words still wrong are single ones.
