# Kabardian / East Circassian (`kbd`)

Rule file `data/rules/kbd.rules`, no word list. Variety: the literary standard (Baksan), Cyrillic. Notation and the
reading of у о е и as for Adyghe (`ady.md`), with the Kabardian values щ щӏ `ɕ ɕʼ`, ху `xʷ`, фӏ `fʼ`, кхъ `qχ`; о is a + w
(къокӏуэ `qawkʷʼa`), a labialised consonant before э is written уэ. The palochka may be typed Ӏ ӏ I l i і 1 |.

Stress is not written; the file stresses a closed last syllable, else the last but one (not measured). G. Moroz describes the same rule for
the dialect of Ulyap and names older grammars of the literary language that agree. It is counted on the stem: the plural -хэ and the case endings
-р -м are left out (унэхэр `wˈənaxar`), as the file does; other endings are not cut off. A stem that itself ends in эм or эр (къалэм) is taken for a case form. Russian loans keep
their stress and are not found (publications.hse.ru, "Ударение в
уляпском говоре кабардинского языка").

Sources: Wikipedia "Kabardian language"; Applebaum & Gordon 2013 (BLS 37); numerals: Wikipedia "Kabardian grammar", E. Chan's numeral survey; мелуан: Kabardian Wikipedia; the zero is the Russian word. `тӏу` is tʼ + у (2 `tʼəw`, 12 `pɕʼəkʷʼətʼ`), not a
labialised stop: neither article has one.

WikiPron `kbd_cyrl_narrow`, split by sha256(word) % 5; test scored once, 2026-12-22. espeak-ng has no Kabardian voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 686 | 78.0% | 6.0% | 83.8% | 4.5% |
| **test** | 176 | **77.3%** | 6.0% | **84.7%** | 3.9% |

Gaps: the glottal onset of a word-initial а (`ʔaːna`) is not written out; unwritten ə inside clusters.
