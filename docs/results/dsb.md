# Lower Sorbian (`dsb`)

Rule file `data/rules/dsb.rules`, no lexicon. Notation: `ɪ` ě, `ɨ` y and ó (`ɛ` for ó before j), `w` ł and hard w, palatalized `Cʲ`
before i ě j, `vʲ` soft w, `ɲ` ń nj, `ɕ ʑ tɕ` ś ź ć/tś, `ʃ ʒ tʃ` š ž č. Initial stress, secondary stress on the penult from
four syllables on, `-ija` words stressed before the ending.

Sources: Wikipedia "Lower Sorbian language", "Sorbian alphabet"; German Wikipedia "Niedersorbische Sprache" (stress of loans: september, internat, kontrola); the table of numerals in Wikipedia "Lower Sorbian language".

| WikiPron `dsb_latn_broad`, uniform | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev (2026-12-22) | 1 642 | 90.1% / 97.4% | 2.2% / 0.6% |
| test, scored once | 368 | 88.0% / 96.7% | 2.4% / 0.7% |

`tools/collapse_dsb.py` folds `ɲ ~ nʲ`, `vʲ ~ j`, `ŋ ~ n` and the raised allophones `e o`, which only a part of the entries
writes. The gold lists `ɨ ɛ ʊ` as readings of ó. espeak-ng has no Sorbian voice.

Gaps: loans that keep a foreign stress (`internat`, `september`); `v` in loans (`absolwent`); the stress is not marked in
the gold.

Scored once at commit 4f8d30d. Changed since (dev 97.4% -> 97.4%): an unsourced word for `@` removed.
