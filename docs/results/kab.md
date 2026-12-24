# Kabyle (`kab`)

Rule file `data/rules/kab.rules`: the Latin orthography of Mammeri, with the letters that people type for it (`ε σ γ ţ`). Single
`b d g k t` are the spirants `β ð ʝ ç θ` except next to the consonants of the table in Wikipedia, Kabyle language (`tamdint` θamðˈint);
double ones are stops.
Numbers are the everyday Arabic-derived ones (`tlata u ɛecrin`, `tseɛ meyya`), the words and `ticert`, `ɣef meyya` checked in Tatoeba sentences.

Gold: Wiktionary, written by one template, phonemic (stops, no spirants). `tools/collapse_kab.py` folds spirants and unwritten emphasis.

| 2026-12-22 | n | broad acc / PER | lang acc / PER |
|---|---|---|---|
| dev | 263 | 46.8% / 16.6% | 98.5% / 0.3% |
| **test** (one look) | 60 | 48.3% / 16.0% | **98.3% / 0.4%** |

The broad score is low on purpose: Kabyle speakers say the spirants. The gold comes from spelling rules too, so `lang` measures
the reading of the letters, not speech. Not measured: stress (put on the last syllable), the spirants themselves, `n w` > bbʷ. No espeak voice.

Numbers: the Wiktionary number module (xmesṭac 15, tseɛṭac 19) and Chan's "Numeral Systems of the World's Languages" (Numeralbank copy),
"Kabyle"; waḥed u ṛebɛin, tseɛ meyya as in the Tatoeba sentences.


## 2026-12-23

- `r` is `rˤ` in a word that has `ḍ ṣ ṭ ẓ` or `x ɣ q`, where the spelling leaves out the dot (`aḍar` aðˤˈarˤ, `aɣrum` aʁrˤˈum, `xrez` χrˤˈəz), and
  `g` is a stop in `ngef` and `angaẓ`: Centre de Recherche Berbère (Inalco), "La notation usuelle du berbère",
  https://www.centrederechercheberbere.fr/tl_files/doc-pdf/bac/bac_notation.pdf . Not scored: the gold is not in this tree; `lang` folds rˤ to r,
  so only `broad` could move.
