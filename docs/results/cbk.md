# Chavacano (`cbk`, also `cbk-zam`)

Rules in `data/rules/cbk.rules`, Zamboanga. The Spanish-based spelling (`cumigo`, `quiere`) and the phonemic Filipino one (`kumigo`) are
read. Consonants are Philippine: `v` b, `z` and soft `c` s, `j` and soft `g` h, `ll` ʎ, `r` and `rr` one tap. Spanish stress rules; the stress of
138 word forms that carry an accent in Tatoeba sentences and are often written without it is in a table (CC BY 2.0 FR, see NOTICE), as are 187 frequent verbs.

Sources: Wikipedia "Chavacano"; Tatoeba sentences for checking.

## Scores

Gold: Wiktionary transcriptions without the rows that keep spelling in the IPA (c, q, z, v, accents, aspiration); this filter does not look at our output.

`tools/eval_rules.py cbk`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_cbk.py`; word accuracy / phone error rate.

| gold | split (words) | system | broad | lang | stress |
|---|---|---|---|---|---|
| wikt_cbk_ipa.tsv | dev (421) | polyg2p | 61.3% / 9.2% | 76.7% / 6.1% | 68.5% of 391 |
| wikt_cbk_ipa.tsv | test (110) | polyg2p | 59.1% / 9.3% | 78.2% / 5.0% | 63.7% of 102 |

## Known gaps

* Verbs written without the accent (`mira` for mirá) are read with penult stress when they are not in the table.
* The affricates of fast speech (`tiene` tʃene, `dios` dʒos) are written tj, dj. Number words are the Spanish ones.
