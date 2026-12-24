# Middle High German (`gmh`)

Rule file `data/rules/gmh.rules`. The poets' language of about 1200 in the normalised spelling of the editions (â ê î ô û, æ œ, iu [yː]);
plain spelling without marks also works, the long vowels then come from the known stems (`zit`, `wip`, `uf`, the verbs of the `rîten` and `gâben`
types). `ie uo üe` are diphthongs, `z zz` [s] after a vowel and [t͡s] elsewhere, `ch` and `h` before t [x], `v` [f], unstressed e [ə].
Letter values compared with German Wikipedia "Mittelhochdeutsche Sprache" (it writes ei ou [ɛɪ̯ ɔʊ̯], the word list ei̯ ou̯, kept here); checked against the dev part of gmh_latn_broad and
wikt_gmh.

Numbers: Wiktionary "Appendix:Middle High German numerals" (einlif, zweinzic, hundert, tūsent; also hunt, zëhenzic 100); the unit stands
first, joined by und.

## Accuracy

Gold: WikiPron `gmh_latn_broad` and Wiktionary `wikt_gmh` (mostly inflected verb forms, written without length marks), split by `sha256(word) % 5` (bucket 0 = test). espeak-ng has no voice for this language.

| set | n | broad: word acc | PER | lang: word acc | PER |
|---|---|---|---|---|---|
| dev (tuned on) | 1495 | 76.1% | 6.5% | 86.0% | 2.7% |
| test (scored once) | 372 | 72.8% | 7.3% | 82.0% | 3.7% |

10 is `zëhen` (t͡sˈɛhən), with the short vowel, in the numbers and as a word.

## Known gaps

* Without circumflexes homographs stay open: `sit`, `rich`, `nagen`, `saz`; use the marked spelling.
* The umlaut e [e] and the old ë [ɛ] are told apart by context (e before nasal plus consonant, ck, tz), not by a dictionary.
* 1100 to 1999 are read with thousand and hundred.
