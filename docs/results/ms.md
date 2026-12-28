# Malay (`ms`, also `msa`, `zsm`)

`src/ms.rs` is [`id::word`](id.md) with the one Malay difference in the word reading (`sy` is `ʃ`; the
Indonesian module writes espeak's `ç`), the ends of words (below), Malay number words (`sifar`, `lapan`, `seratus`, `sebilion`),
symbol names (`peratus`, `paun sterling`) and English-style letter names for acronyms. The two languages
spell every sound alike, so the rules, the stress (penultimate, or the last syllable when the penult is a
schwa) and the e-table are Indonesian's, after the Malay rule and table for e / ə below. See `docs/results/id.md` for the rule list.

## Accuracy vs Wiktionary (WikiPron `msa_latn_broad.tsv`)

`tools/eval_acc.py ms` with `tools/collapse_ms.py` (the Indonesian collapse plus word-final `a` / `ə`,
which the gold lists as variants).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (3 310, frequency-weighted) | **98.3%** | 1.3% | 95.5% | 3.5% |
| every gold word (`--all`, uniform) | **91.2%** | 1.8% | 78.7% | |

2026-12-22: `--all` 91.1% -> 91.2% (Indonesian's learned-word rule). The text pass reads `RM15.50` lima belas ringgit lima
puluh sen, `31/8/1957` with the month name, `pukul 10.30`, phone numbers, `En.` / `Pn.`; unit tests only.

Because of the folds of final `a`/`ə` and `k`/`ʔ` the score does not test these two at all; see below. The e-table
was built from Indonesian data, so Malay words with a different e reading (`abet` abət, `ape` apə,
`anteng`) are the main remaining mismatches, with loans (`bank` baŋk, `aluminium`).

## The ends of words (2026-12-25)

As in the usual speech of Malaysia and Singapore (Johor-Riau), and as espeak's `ms`: a word-final open `a` is `ə` (`kita` kˈitə) and `k` after a
vowel is `ʔ` (`anak` ˈanaʔ). The narrow Wiktionary list has `ə` for 454 of its 601 words in `-a` and `ʔ` for 498 of its 563 pronunciations in `-k`; in
recordings of Malaysian speakers a phone recogniser heard `k` in 11 of 275 such words. Until that date the module wrote `a` and `k`, as the older
"baku" norm. Names and loans get the same ends (`Amerika`, `projek`), where Wiktionary often has `a` and `k`. Unlike espeak, stress is never on a schwa penult.

## e and ə (2026-12-28)

An e before a full e or an o in the last syllable of the stem is full too (`leher` lˈɛhɛr, `tempoh` tˈɛmpoh, `lesen` lˈɛsɛn). A table of
Malay stems goes before the Indonesian one (`mesin` mˈɛsin, `kesan` kəsˈan, `sepak` sˈɛpaʔ). An open `a` at the end is `ə` after a schwa as
well (`kena` kənˈə). The scores above are from before this change: some of these words were found through the same word list.

## Known gaps

* e / ə in rarer stems that the Malay table does not have.
* The final `r` that Johor-Riau drops is written; `k` before a suffix (`anaknya`) is not glottalised.

## 2026-12-23: faults of the text pass

gh is ɣ (loghat, baligh); hebat, merah have e, selesa and keretapi have ə e (Kamus Dewan spellings mé·rah, hé·bat, se·lé·sa, ke·ré·ta).

## 2026-12-25: frequent words

- `dekat` has ə, `tema` e, as in Indonesian.
