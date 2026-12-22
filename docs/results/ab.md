# Abkhaz (`ab`)

Rule file `data/rules/ab.rules`. Variety: the literary standard (Abzhywa), Cyrillic, with the letters ԥ ӷ of 1996 and the
older ҧ ҕ; the Bzyp letters ҫ ҙ х' are read too. The spelling writes every consonant: aspirated `kʰ`, ejective `kʼ`,
palatal `ʲ`, labialised `ʷ`. и у are `j w` next to a vowel.

Not written: stress, which is contrastive and moves inside the paradigm (Dybo's rule needs the accent class of every
morpheme). The file stresses a closed last syllable, the ending -ра and stems of one open syllable after the article (акы́,
агәы́), else the last but one. Of the 25 dev words whose Wiktionary entry marks stress, 21 are right (this rule was made with them).

Sources: Wikipedia "Abkhaz phonology", "Abkhaz alphabet" (after Hewitt and Chirikba); numerals: V. Chirikba in E. Chan's
survey, Omniglot, and the year numbers of Abkhaz Wikipedia.

WikiPron `abk_cyrl_narrow` + `abk_cyrl_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 828 | 58.9% | 10.3% | 82.5% | 4.1% |
| **test** | 208 | **54.8%** | 10.9% | **84.6%** | 3.3% |

The distance between the two scores is notation: the gold writes the marks in another order (`tʰʷ`, `kʼʲ`) and mixes
phonemic /əw əj aw/ with `u i o`. A lexicon with stress would be the next step.
