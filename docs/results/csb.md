# Kashubian (`csb`)

Rule file `data/rules/csb.rules`, no lexicon. Literary spelling. Notation: `ɞ` ô, `ɜ` ë, `e` é, `o` ó, `wɛ` ò, `wu` ù, `wo`
for ó after a labial or velar, `r̝` for rz (`ʂ` after a voiceless consonant), `ʃ ʒ tʃ dʒ`, nasal `ã ɔ̃`; w is lost before
the glide of ò ù ó (`wòda` `wˈɛda`). Voicing as in Polish.

Sources: Wikipedia "Kashubian language" (after Breza & Treder 1981, Makùrôt 2016), "Kashubian alphabet"; numerals: Jassem and Treder in
Chan's "Numeral Systems of the World's Languages" (Numeralbank copy), spelling as in the Kashubian Wikipedia.

| WikiPron `csb_latn_broad`, uniform | n | word acc | PER |
|---|---|---|---|
| dev (2026-12-22) | 2 290 | 99.7% | 0.1% |
| test, scored once | 535 | 99.6% | 0.1% |

Broad fold only. espeak-ng has no Kashubian voice.

Gaps: the stress is free and partly mobile in the north and centre and is not written in the spelling; the file writes the
fixed initial stress of the south, which is not measured (no marks in the gold). The Tatoeba sentences mix spellings
(`wòn`, `kniżka`), read as written.

Scored once at commit 82038c0. Changed since (dev 99.7% -> 99.7%): `[units]` added; the words for the decimal comma, `£` and `@`
removed, because the Kashubian Wikipedia does not attest them (3,5 is read as two numbers).
