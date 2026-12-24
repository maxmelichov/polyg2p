# Malay (`ms`, also `msa`, `zsm`)

`src/ms.rs` is [`id::word`](id.md) with the one Malay difference in the word reading (`sy` is `ʃ`; the
Indonesian module writes espeak's `ç`), Malay number words (`sifar`, `lapan`, `seratus`, `sebilion`),
symbol names (`peratus`, `paun sterling`) and English-style letter names for acronyms. Malay and
Indonesian share the spelling to the letter for every sound and for the e / ə ambiguity, so the
rules, the stress (penultimate, or the last syllable when the penult is a schwa) and the e-table
are Indonesian's. See `docs/results/id.md` for the rule list.

## Accuracy vs Wiktionary (WikiPron `msa_latn_broad.tsv`)

`tools/eval_acc.py ms` with `tools/collapse_ms.py` (the Indonesian collapse plus word-final `a` / `ə`,
which the gold lists as variants).

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| top 20k frequent words found in the gold (3 310, frequency-weighted) | **98.3%** | 1.3% | 95.5% | 3.5% |
| every gold word (`--all`, uniform) | **91.2%** | 1.8% | 78.7% | |

2026-12-22: `--all` 91.1% -> 91.2% (Indonesian's learned-word rule). The text pass reads `RM15.50` lima belas ringgit lima
puluh sen, `31/8/1957` with the month name, `pukul 10.30`, phone numbers, `En.` / `Pn.`; unit tests only.

Because of the final-`a`/`ə` fold the score does not test final `a` at all; see below. The e-table
was built from Indonesian data, so Malay words with a different e reading (`abet` abət, `ape` apə,
`anteng`) are the main remaining mismatches, with loans (`bank` baŋk, `aluminium`).

## Differences from espeak's `ms`

espeak reads Johor-Riau Malay: a word-final open `a` is `ə` (`bahasa` bahˈasə), a final `k` is `ʔ`
(`anak` ˈanaʔ), and it stresses the first syllable in some words with a schwa penult. Standard
(baku) Malay and the broad gold keep `a` and `k`, so this module does too. In these
three points the output differs from espeak's `ms`.

## Known gaps

* e / ə stems that differ between Malay and Indonesian (the table is Indonesian's).
* Johor-Riau pronunciation is not offered; `k` before a consonant is not glottalised.

## 2026-12-23: faults of the text pass

gh is ɣ (loghat, baligh); hebat, merah have e, selesa and keretapi have ə e (Kamus Dewan spellings mé·rah, hé·bat, se·lé·sa, ke·ré·ta).
