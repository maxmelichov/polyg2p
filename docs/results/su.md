# Sundanese (`su`, also `sun`)

Rules in `data/rules/su.rules` for the EBS spelling and the Priangan (Bandung) standard. The spelling is phonemic: `é` is `e`, plain
`e` is `ə`, `eu` is `ɤ`, `c j` are `tʃ dʒ`. Stress is on the penult, on the last syllable when the penult is `ə`. Number words are the
CLDR ones. 143 frequent words that are often written without the accent (`hejo`, `awewe`, `planet`) come from the Google lexicon
(Apache 2.0, see NOTICE).

Sources: Wikipedia "Sundanese language"; Google language-resources `su/data/lexicon.tsv`; CLDR `rbnf/su.xml`.

## Scores

Scored on the entries of the Google language-resources Sundanese lexicon that occur in running Sundanese text (su Wikipedia, 8 times or more, lower case); about one word in six of them is English (`industries`, `connection`) and is counted as an error. The `[words]` table was made from the dev part.

`tools/eval_rules.py su`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_su.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| sun_freq.tsv | dev (2648) | polyg2p | 85.9% / 4.7% | 87.6% / 4.4% |
| sun_freq.tsv | test (675) | polyg2p | 80.0% / 5.2% | 81.5% / 4.9% |

## Known gaps

* Words written without the accent of `é` that are not in the list are read with `ə`.
* The glides `j w` after a high vowel (`miang` mijaŋ) and the glottal stop between equal vowels are not written, as in the lexicon.
* Aksara Sunda (Unicode Sundanese block) is not read.

## 2026-12-23

* `n` before the suffix `-keun` is n (`ngajalankeun ŋad͡ʒalˈankɤn`; an order error had made it ŋ), `kk` is one k, as the other double letters (`nunjukkeun`).
* Loans: `e` in `-ens-` and before a consonant and `-ia` (`sensor`, `indonesia`).

Read off the dev part of the lexicon (Apache 2.0). On its entries that occur in 120 articles of the Sundanese Wikipedia and are not in `[words]`: 2,310 looked at 84.8% -> 85.8%, 1,190 not looked at 86.5% -> 86.6%; half of the rest is English.

* *-isme* ends in `ə` (59 of 70 development words of the lexicon); at the start of a word *e* is `ə` before *mpl mpr mpu*, *nda nde ndu*, *ngg ngk* (*empuk, endah, enggon*), and `e` before the other *mp nd ng*, which are loans (*empati, endokrin*). These lines had never applied. All `e/ə` right in 7,363 of the 13,381 development words of the whole lexicon with an e, 7,325 before; the table above was not taken again.
