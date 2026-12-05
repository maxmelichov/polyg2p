# Kinyarwanda (`rw`)

Rules only (`src/rw.rs`). **Accuracy unmeasured**: WikiPron has no Kinyarwanda list and espeak-ng has no Kinyarwanda voice,
so there is no gold and no baseline. The rules are the orthography table of the Wikipedia article "Kinyarwanda" (CC BY-SA,
read as documentation, nothing copied): `c` `tʃ`, `cy` `c`, `j` `ʒ`, `jy` `ɟ`, `sh` `ʃ`, `shy` `ç`, `ts`, `pf`, `ny` `ɲ`, `r` `ɾ`,
`y` `j`, a nasal before `k`/`g` `ŋ`, five vowels.

Not covered: tone and vowel length are not written and not predicted; the glide-plus-consonant sequences (`mw`, `bw`,
`ry` ...) are written letter by letter; no stress marks; numbers: `cardinal` reads 0 to 999,999,999 (`icumi na rimwe`, `makumyabiri`, `mirongo itatu`, `ijana`, `magana abiri`, `igihumbi`, `ibihumbi`, `miliyoni`), larger ones digit by digit. Uncertain: the unit after `na` drops its initial vowel (`na munani`, `na cyenda`, `na cumi`), and the concord forms of `ibihumbi`/`miliyoni` for 8 and 9. Unit tests only, no gold. Only the unit tests (five words) check it.

Known limitation: the thousands multiplier and the added part are both joined with the same word, so 10 001 and 11 000 are read identically. The language has no separate standard spoken form that the module could use, so none is invented.
