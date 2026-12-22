# Ingush (`inh`)

Rule file `data/rules/inh.rules`. Variety: literary standard, Cyrillic. **Status: indicative**, for the reasons given for
Chechen (`ce.md`): vowel length and most diphthongs are not written. оа is `oa`, аь `æ`, ий уй `iː`, ув `uː`; е о at the
end of a word are `ie uo`. The palatal `kʲ ɡʲ` and the ultra-short vowels are not written either and are left out.

Sources: Wikipedia "Ingush language" (after Nichols 2011); numerals: the article on numerals of the Ingush Wikipedia. The number
tables of Omniglot and languagesandnumbers.com have р misread as п (бапхӏ, эзап) and were corrected with it.

WikiPron `inh_cyrl_broad`, split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 222 | 50.5% | 19.8% | 87.8% | 3.7% |
| **test** | 62 | **46.8%** | 18.2% | **82.3%** | 6.2% |

The lang score ignores vowel length and the notation of `q ʕ x æ kʲ`.
