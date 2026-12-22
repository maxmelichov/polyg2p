# Etruscan (`ett`)

Rule file for the Old Italic script and the usual transliteration (`mi araθia velaveśnaś`). Read from
[Etruscan language](https://en.wikipedia.org/wiki/Etruscan_language): four
vowels, no voiced stops, θ φ χ aspirated stops, z ts, ś ʃ, stress on the first syllable. The article has f as ɸ and a as ɑ; the file
writes f and a like most of the gold. 𐌅𐌇 as f and the glides of the diphthongs are general knowledge. No numbers: the words are known only in part
([Etruscan numerals](https://en.wikipedia.org/wiki/Etruscan_numerals)).

Gold: WikiPron `ett_ital_broad` and the kaikki.org extract (234 words). It mixes transliteration with IPA (c for k, χ for kʰ);
`tools/collapse_ett.py` folds those.

| 2026-12-22 | dev (184) | test (50) |
|---|---|---|
| broad, word accuracy / PER | 54.9% / 10.4% | 60.0% / 10.6% |
| with the folds | 85.9% / 3.3% | 84.0% / 3.9% |

The test part was scored once, at commit 6d3ceaf; only the header changed since. espeak-ng has no voice for it.
