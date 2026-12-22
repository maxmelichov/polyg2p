# Ancient Greek (`grc`, `grc-koine`, `grc-koine4`, `grc-byz`)

Rule files (`data/rules/grc*.rules`), polytonic spelling. Four periods, each a scholarly reconstruction:

| code | period | who |
|---|---|---|
| `grc` | Attic, 5th century BC | W. S. Allen, *Vox Graeca* |
| `grc-koine` | 1st century AD, papyri of Roman Egypt | F. T. Gignac's grammar of the papyri; G. Horrocks, *Greek* |
| `grc-koine4` | 4th century AD | Horrocks |
| `grc-byz` | about the 10th century | Horrocks |

A later pronunciation is Modern Greek (`el`). The Attic output has the pitch accent (`á` acute on a short vowel, `ǎː` on a
long one, `âː` circumflex) together with the mark `ˈ`; the others have stress. A grave is `ˈ` without a pitch mark, and
nothing on a word of one syllable.

## Gold

WikiPron `grc_grek_broad.tsv` lists up to five periods for a word without saying which is which.
`tools/grc_gold.py` separates them by single letters (Attic alone has pitch marks, β is b β or v, αι is ɛ or e, οι is y or
i ...), not by these rules. These transcriptions are written by a Wiktionary module, so the score is agreement with that
reconstruction, not with recorded speech. Development and test are split by `sha256(word) % 5` (`tools/eval_rules.py`).

2026-12-22, word accuracy / phone error rate:

| file | dev | test | espeak-ng `grc`, test |
|---|---|---|---|
| `grc` broad | 92.1% / 1.2% (45 035) | 91.9% / 1.3% | 0.0% / 25.2% |
| `grc` vowel length of α ι υ not scored | 99.4% / 0.2% | 99.3% / 0.3% | 0.0% / 23.5% |
| `grc-koine` | 99.7% / 0.1% (46 094) | 99.6% / 0.1% | 17.3% / 23.1% |
| `grc-koine4` | 99.0% / 0.2% (46 303) | 98.9% / 0.3% | 17.5% / 24.7% |
| `grc-byz` | 99.0% / 0.2% (46 370) | 98.8% / 0.3% | 19.4% / 23.9% |

espeak-ng writes no pitch, so its 0% on Attic is partly notation. Without pitch, length and stress (8 000 dev words) it has
41.9% / 10.4% and polyg2p 99.6% / 0.1%: espeak reads φ θ χ as fricatives next to an otherwise classical vowel system.

## Known gaps

* α ι υ have no length in the spelling. The accent rules, the endings and about 50 stems give it (`χώρα` kʰˈɔ̌ːraː); the rest
  is read short, which is wrong for about one word in fourteen. Text with macrons (ᾱ ῑ ῡ) is read as written.
* Text without accents gets no accent at all.
* Words are read one by one: no assimilation across words (τὸν βασιλέα is not tom b...).
* The 4th century and later gold voices κ after γ but not π τ after a nasal; the files voice neither.
* Attic φ θ χ after ἐκ and γ before μ follow the gold and Allen (kʰ, ŋ).
