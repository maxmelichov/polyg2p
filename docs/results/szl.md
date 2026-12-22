# Silesian (`szl`)

Rule file `data/rules/szl.rules`, no lexicon. Ślabikŏrz spelling; `ů ó ą ę š č ž` of other habits are read too.
Notation: `ɪ` for y, `ʂ ʐ tʂ` for sz ż/rz cz, `ɕ ʑ tɕ dʑ ɲ` for the soft series, `o` for ō, `wɔ` for ô, stress on the
penult. ŏ is written `ɔ` (most of Upper Silesia; `ɔw`/`ɛw` around Opole), final ã `ã`.

Sources: Wikipedia "Silesian orthography", "Silesian language", "Silesian grammar" (numerals).

| WikiPron `szl_latn_broad`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 1 874 | 99.4% | 0.1% |
| test, scored once | 503 | 98.4% | 0.3% |

Broad fold only (no language-specific fold). The gold lists all three readings of ŏ; it has no stress marks, so the stress
is not measured. espeak-ng has no Silesian voice.

Gaps: German names with r+z or n+h (`fyrzich`, `krankynhaus`), `ou` in loans, hyphen-free compounds. Numbers use one form
of 21, 22 (`dwadzieścia jedyn`), not the older inverted `jedyn a dwadzieścia`.

Scored once at commit 82038c0. Changed since (dev 99.4% -> 99.4%): `[units]` added; words that I had written without a source checked
against the Silesian Wikipedia: `dr` dochtor, `nr` numer corrected, the words for `=`, `£` and `@` removed (no attestation found).
