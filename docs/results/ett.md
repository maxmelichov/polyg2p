# Etruscan (`ett`)

Rule file for the Old Italic script and the usual transliteration (`mi araθia velaveśnaś`). Reconstruction: H. Rix. Four
vowels, no voiced stops, θ φ χ aspirated stops, z ts, ś ʃ, stress on the first syllable. No numbers: the words for zero,
100 and 1000 are not known.

Gold: WikiPron `ett_ital_broad` and the kaikki.org extract (234 words). It mixes transliteration with IPA (c for k, χ for kʰ);
`tools/collapse_ett.py` folds those.

| 2026-12-22 | dev (184) | test (50) |
|---|---|---|
| broad, word accuracy / PER | 54.9% / 10.4% | 60.0% / 10.6% |
| with the folds | 85.9% / 3.3% | 84.0% / 3.9% |
