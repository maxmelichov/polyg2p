# Shona (`sn`)

Rules only (`src/sn.rs`). **Accuracy unmeasured**: Wiktionary transcribes single letters but almost no words, no espeak-ng voice. The rules are the digraph table of the
Wikipedia article "Shona language" (CC BY-SA, read as documentation): `ch sh zh` `tʃ ʃ ʒʱ`; breathy `bh dh vh nh mh` as
consonant + `ʱ`; `bv dz pf ts`; the whistled sibilants `sv zv tsv dzv` approximated as `sɸ zβ tsɸ dzβ`; `ng` `ŋɡ`, `n'`/`ng'` `ŋ`,
`ny` `ɲ`, `y` `j`.

One assumption not taken from the source: stress `ˈ` on the penultimate syllable (the article gives no stress rule).
Not covered: tone; the unusual `sw`, `ty`, `dy` values; numbers: `cardinal` reads 0 to 999,999,999 (`makumi maviri`, `zana`, `mazana`, `chiuru`, `zviuru`, `miriyoni`), larger ones digit by digit. Uncertain: the `ne-` forms after a ten or hundred (`gumi nemwe`) and the plural of `miriyoni`; unit tests only.

Known limitation: the thousands multiplier and the added part are both joined with the same word, so 10 001 and 11 000 are read identically. The language has no separate standard spoken form that the module could use, so none is invented.

## 2026-12-22

Plain `b d` are the implosives `ɓ ɗ` (stops after a nasal), `v` is the approximant `ʋ`, `h` is `ɦ`, as in the consonant table of the
article. Clock times, `-5`, `5–10 kg`, thousands and units (`5 km`, `120 km/h`) are read.

## 2026-12-23: foreign names and acronyms

Shona allows only open syllables (Wikipedia "Shona language", Phonology) and has no `ph` in its consonant table: in names `ck` and a doubled
consonant are one consonant (`Ricky` `rˈiki`, `satellite`), `ph` is `f`, `y` with no vowel behind it is `i`. An acronym after a prefix is spelled.
