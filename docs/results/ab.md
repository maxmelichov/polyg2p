# Abkhaz (`ab`)

Rule file `data/rules/ab.rules`. Variety: the literary standard (Abzhywa), Cyrillic, with the letters ԥ ӷ of 1996 and the
older ҧ ҕ; the Bzyp letters ҫ ҙ х' are read too. The spelling writes every consonant: aspirated `kʰ`, ejective `kʼ`,
palatal `ʲ`, labialised `ʷ`. и у are `j w` next to a vowel.

Not written: stress, which is contrastive and moves inside the paradigm (Dybo's rule needs the accent class of every
morpheme). The file stresses a closed last syllable, the ending -ра and stems of one open syllable after the article (акы́,
агәы́), else the last but one. Of the 25 dev words whose Wiktionary entry marks stress, 21 are right (this rule was made with them).

ы beside ҩ is [ʏ], and и between a consonant and a vowel is ы + й [əj]: the table of vowels in the Abkhaz Wikipedia, "Аԥсуа бызшәа"
(арҵаҩы, ақьаҳиа).

Sources: Wikipedia "Abkhaz phonology", "Abkhaz alphabet" (after Hewitt and Chirikba); numerals: V. Chirikba in E. Chan's
survey, the list of counting words and the year numbers of Abkhaz Wikipedia, Wiktionary (zero).

WikiPron `abk_cyrl_narrow` + `abk_cyrl_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev, 2026-12-23 | 828 | 59.7% | 9.9% | 84.8% | 3.6% |
| **test** | 208 | **54.8%** | 10.9% | **84.6%** | 3.3% |

The distance between the two scores is notation: the gold writes the marks in another order (`tʰʷ`, `kʼʲ`) and mixes
phonemic /əw əj aw/ with `u i o`. A lexicon with stress would be the next step.

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.

The test line is the one look of 2026-12-22, before the changes of 2026-12-23.
