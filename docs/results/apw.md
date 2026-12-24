# Western Apache (`apw`)

San Carlos / White Mountain, built on `nv.rules` (same letters): acute = high tone, ogonek = nasal, doubled = long. h at the end of a syllable is x.

Notation (`tools/collapse_apw.py`): the gold mixes several narrow transcriptions, with tones as accents, as pitch numbers or absent, ejectives as t + ʔ, plain stops voiced or not. All tones are folded; they follow the accents of the spelling. The scores are indicative only: the entries disagree with each other.

Numbers: 1 to 100, 200, 1000, 2000 after W. J. de Reuse in "Numeral Systems of the World's Languages" (Chan, Numeralbank copy); a rest after hundreds is joined as after tens, zero has no source. `ṉ` of the Bible
spelling is nt (`Nṉee`), a macron is mid tone. Both came after the scores below.

Sources: Wikipedia (Western Apache language).

## Scores

Gold: apw_latn_narrow. Word accuracy / phone error rate, split by sha256(word) % 5 (2026-12-22).

| set | n | system | broad | with the notation pairs |
|---|---|---|---|---|
| dev | 120 | polyg2p | 0.0% / 80.6% | 49.2% / 16.2% |
| test | 27 | polyg2p | 0.0% / 88.4% | 48.1% / 22.8% |

2026-12-23: the ogonek typed as another hook and `tl` for `tł` are read; [tʰs] and [tsʰ] are one notation in the fold: 49.2% before, 50.0% now. The wrong words disagree with each other: breath marked or not, nasal
vowels and glottal stops of the spelling left out or added.
