# Upper Sorbian (`hsb`)

Rule file `data/rules/hsb.rules`, no lexicon. Notation: `ɪ` ě, `ʊ` ó, `ɨ` y, `ʀ` r, `w` for ł and w, `tʃ dʒ` for ć/č and dź,
soft labials and r as consonant + `j`, `ɲ ɥ` for nj wj, `kʰ` for ch at the start of a word, `jn` for ń. Initial stress, secondary
stress on the penult from four syllables on.

Sources: Wikipedia "Upper Sorbian language" (phonology after Howson 2017, Stone 2002, Šewc-Schuster 1984), "Sorbian alphabet"; German Wikipedia "Obersorbische Sprache" (stress of loans).

| WikiPron `hsb_latn_broad`, uniform | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev (2026-12-22) | 903 | 81.5% / 98.7% | 4.5% / 0.3% |
| test, scored once | 223 | 81.2% / 97.3% | 4.9% / 0.7% |

The gold has two groups of entries: one writes `minjena` `mʲijɲɛna` (soft phones and a glide before them), the other
does not (`mjɛxki`, `nanja`). `tools/collapse_hsb.py` folds that difference, `h ~ ɦ` and `ŋk ~ nk`. espeak-ng has no Sorbian voice.

Loans in `-ija`, `-tura`, `-isterstwo`, `-jón`, `-ěrować`, `-ulować`, `-izować` have the stress before the ending (`aɡitˈaʦija`, `kɔpˈɪʀɔwaʧ`).

Gaps: other loans that keep a foreign stress (`student`, `matematika`) get the initial one; the stress is not marked in the gold.

Scored once at commit 4f8d30d. Changed since (dev 98.7% -> 98.7%): the abbreviation `wzgl.` (its expansion is not attested in the
Upper Sorbian Wikipedia) and an unsourced word for `@` removed.
