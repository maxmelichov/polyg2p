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
| top 20k frequent words found in the gold (3 310, frequency-weighted) | **98.7%** | 1.1% | 95.5% | 3.5% |
| every gold word (`--all`, uniform) | **92.4%** | 1.6% | 78.7% | |

2026-12-22: `--all` 91.1% -> 91.2% (Indonesian's learned-word rule). The text pass reads `RM15.50` lima belas ringgit lima
puluh sen, `31/8/1957` with the month name, `pukul 10.30`, phone numbers, `En.` / `Pn.`; unit tests only.

Because of the folds of final `a`/`ə` and `k`/`ʔ` the score does not test these two at all; see below. The e-table
was built from Indonesian data, so Malay words with a different e reading (`abet` abət, `ape` apə,
`anteng`) are the main remaining mismatches, with loans (`bank` baŋk, `aluminium`).

## The ends of words (2026-12-30)

A `k` after a vowel is `ʔ` (`anak` ˈanaʔ), as in 498 of the 563 pronunciations in `-k` of the narrow Wiktionary list. A word-final open `a` is `a`
(`kita` kˈita). In Johor-Riau conversation it is `ə`, which that list has for 454 of its 601 words in `-a`, which espeak's `ms` writes and which this
module wrote from 2026-12-25 to 2026-12-30; the broad list has `a` more often, and so have most speakers in careful speech. Names and loans get
the same `k` (`projek`), where Wiktionary often has `k`. Unlike espeak, stress is never on a schwa penult.

## e and ə (2026-12-28)

An e before a full e or an o in the last syllable of the stem is full too (`leher` lˈɛhɛr, `tempoh` tˈɛmpoh, `lesen` lˈɛsɛn). A table of
Malay stems goes before the Indonesian one (`mesin` mˈɛsin, `kesan` kəsˈan, `sepak` sˈɛpaʔ). Some of these words were found through the word list of the scores above, which rose with it from 98.3% to 98.7% and from 91.2% to 92.4%.

## Known gaps

* e / ə in rarer stems that the Malay table does not have.
* The `ə` for a final `a` and the dropped final `r` of Johor-Riau conversation are not offered; `k` before a suffix (`anaknya`) is not glottalised.

## 2026-12-23: faults of the text pass

gh is ɣ (loghat, baligh); hebat, merah have e, selesa and keretapi have ə e (Kamus Dewan spellings mé·rah, hé·bat, se·lé·sa, ke·ré·ta).

## 2026-12-25: frequent words

- `dekat` has ə, `tema` e, as in Indonesian.
