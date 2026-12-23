# Wolof (`wo`)

Rule file `data/rules/wo.rules`: Wolof of Senegal, official Latin orthography. `e o` are `ɛ ɔ`, `é ó` `e o`, `ë` `ə`, doubled letters and `à` are long, `c j` `tʃ dʒ`. Final `b d j g` after
a vowel are `p t tʃ k` (`fab` `fap`, `néeg` `neːk`), doubled ones stay; after `i u é ó` earlier in the word `e o` are closed (`téere` `teːre`). Source of both: decree
2005-992, articles 5 and 11 (Journal officiel du Sénégal 6280, 27 May 2006, in French: vie-publique.sn). They came after the scores below, which were not run again. Stress is on the first syllable.

French spellings are read too: `gn` is `ɲ` (`gno` = `ño`; not in `jàng-na`), `ou` is `u` (`souf` = `suuf`, without the length). Source:
cours-langues-audio.com, Wolof lesson 86. In names `c` before a consonant is `k` and a final `y` after one is `i`.

Numbers: 1 to 100, 1000 and the powers of ten from UniNum, Google's table of number names (Ritchie et al. 2019, Numeralbank copy); fanweer
30 as in Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), "Wolof", and in the FLORES-200 sentences; tus 0 from the
Wiktionary number module. ak joins every part.

## Accuracy

Gold: the English Wiktionary's Wolof entries (kaikki.org extract, CC BY-SA, evaluation only), 79 rows, split by `sha256(word) % 5`. The 37 example words of the XPF corpus agree in 35
(the other two write `n` for `ɲ ŋ` before a consonant).

| set | word accuracy (broad / lang) | PER (broad / lang) |
|---|---|---|
| dev, 54 words | 61.1% / 98.1% | 19.0% / 0.5% |
| test, 16 words, scored once 2026-12-22 | 56.2% / 100.0% | 13.9% / 0.0% |

The sets are small. The ALFFA lexicon (32,000 words) spells its phones with the letters of the word and was not used.

espeak-ng has no voice for the language.

`eval_rules.py wo` without `--gold` takes the longer list `wikt_wo`, which also has single letters and digraphs as entries: dev 62 rows,
`lang` 85.5%, PER 5.0%.

## Known gaps

* Compounds above 100 follow the pattern of the numbers below; not checked by a native speaker.
* Other French words are read with Wolof letters unless they are respelled.
* `à` is long here (Wikipedia, r12a); the decree calls it a more open short `a` without a long partner.
