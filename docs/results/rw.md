# Kinyarwanda (`rw`)

Rules only (`src/rw.rs`). **Accuracy unmeasured**: Wiktionary has 12 Kinyarwanda transcriptions and espeak-ng has no Kinyarwanda voice,
so there is no usable gold and no baseline. The rules are the orthography table of the Wikipedia article "Kinyarwanda" (CC BY-SA,
read as documentation, nothing copied): `c` `tʃ`, `cy` `c`, `j` `ʒ`, `jy` `ɟ`, `sh` `ʃ`, `shy` `ç`, `ts`, `pf`, `ny` `ɲ`, `r` `ɾ`,
`y` `j`, a nasal before `k`/`g` `ŋ`, five vowels.

Not covered: tone and most of the vowel length are not written and not predicted; the glide-plus-consonant sequences (`mw`, `bw`,
`ry` ...) are written letter by letter; no stress marks; numbers: `cardinal` reads 0 to 999,999,999 (`icumi na rimwe`, `makumyabiri`, `mirongo itatu`, `ijana`, `magana abiri`, `igihumbi`, `ibihumbi`, `miliyoni`), larger ones digit by digit. Uncertain: the unit after `na` drops its initial vowel (`na munani`, `na cyenda`, `na cumi`), and the concord forms of `ibihumbi`/`miliyoni` for 8 and 9. Unit tests only, no gold. Only the unit tests (five words) check it.

11 000 (`ibihumbi cumi na kimwe`) and 10 001 (`ibihumbi cumi na rimwe`) differ: the unit of the thousands agrees with `ibihumbi`, as in the source below; the form of 1 follows that rule and is not in the source itself.

## 2026-12-22

`b` is `β` before a vowel except after `m` (`ejobundi`), and a vowel before a nasal + consonant is long unless it opens the word
(`umuganga`). Both agree with the 12 Wiktionary rows, which were read while writing the rules, so they are no test. `9,000` is nine
thousand, the decimal word is `n'ibice` (was `gutyo`, "thus"). Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read.

## 2026-12-23: sources in the language itself

Kinyarwanda course, elias.unix.fas.harvard.edu/node/1483: a numeral loses its first vowel right after a noun (`magana cyenda`, `ibihumbi munani`), `na` before a vowel is `n'` (`ijana n'umunani`), and the unit
of the thousands agrees with ibihumbi (`ibihumbi cumi na bitanu` 15 000). The state schoolbook (REB, Ikinyarwanda S2, 9.3) confirms that vowel length and tone are not written; no rule there predicts them.

## 2026-12-23: faults of the text pass

A unit may stand before its number (km 5).
