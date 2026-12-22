# Kabardian / East Circassian (`kbd`)

Rule file `data/rules/kbd.rules`, no word list. Variety: the literary standard (Baksan), Cyrillic. Notation and the
reading of у о е и as for Adyghe (`ady.md`), with the Kabardian values щ щӏ `ɕ ɕʼ`, ху `xʷ`, фӏ `fʼ`, кхъ `qχ`; о is a + w
(къокӏуэ `qawkʷʼa`), a labialised consonant before э is written уэ. The palochka may be typed Ӏ ӏ I l i і 1 |.

Stress is not written; the file stresses a closed last syllable, else the last but one (not measured).

Sources: Wikipedia "Kabardian language"; Applebaum & Gordon 2013 (BLS 37); numerals: Omniglot, E. Chan's numeral survey.

WikiPron `kbd_cyrl_narrow`, split by sha256(word) % 5; test scored once, 2026-12-22. espeak-ng has no Kabardian voice.

| set | words | word acc broad | PER broad | word acc lang | PER lang |
|---|---|---|---|---|---|
| dev | 686 | 78.0% | 6.0% | 83.8% | 4.5% |
| **test** | 176 | **77.3%** | 6.0% | **84.7%** | 3.9% |

Gaps: the glottal onset of a word-initial а (`ʔaːna`) is not written out; unwritten ə inside clusters.
