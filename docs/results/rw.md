# Kinyarwanda (`rw`)

Rules only (`src/rw.rs`). **Accuracy unmeasured**: WikiPron has no Kinyarwanda list and espeak-ng has no Kinyarwanda voice,
so there is no gold and no baseline. The rules are the orthography table of the Wikipedia article "Kinyarwanda" (CC BY-SA,
read as documentation, nothing copied): `c` `tʃ`, `cy` `c`, `j` `ʒ`, `jy` `ɟ`, `sh` `ʃ`, `shy` `ç`, `ts`, `pf`, `ny` `ɲ`, `r` `ɾ`,
`y` `j`, a nasal before `k`/`g` `ŋ`, five vowels.

Not covered: tone and vowel length are not written and not predicted; the glide-plus-consonant sequences (`mw`, `bw`,
`ry` ...) are written letter by letter; no stress marks; numerals stay digits. Only the unit tests (five words) check it.
