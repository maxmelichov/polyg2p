# Dhivehi, Maldivian (`dv`)

Rule file `data/rules/dv.rules`, Malé standard, Thaana script. Every vowel is written; the rules are about the consonants:

* `އް` is the length of the next consonant (`ދައްކަނީ dakkaniː`) and `ʔ` at the end; `ށް` stays `ʂ`, `ތް` `t`;
* `ނ` without a sign is the short nasal of a prenasalised stop (`ކަނޑު kaɳɖu`), written as nasal + stop as in our Sinhala,
  because the raised letters are not in the symbol set;
* the dotted letters of Arabic words keep their Arabic value (`ޙ ħ`, `ޠ tˤ`, `ޤ q`).

Sources: Cain and Gair 2000, Fritz 2002; number words from Omniglot (0 to 30, tens and up), 31 to 99 as tens and units.

| WikiPron `div_thaa_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 1 212 | 55.7% / 96.9% | 14.3% / 0.7% |
| **test** (one look) | 328 | **57.9% / 97.6%** | **13.7% / 1.0%** |

`lang` (`tools/collapse_dv.py`) merges the signs on which the transcribers differ: `a/ə` for the one open vowel, the apical
mark on `s z`, `ʋ v w`, the three ways to write a long consonant, and the raised nasals. espeak-ng has no Dhivehi voice.

Known gaps: speakers of Malé say final `ށް ތް` as a glottal stop, which the file does not do because the gold does not;
the older counting words (base 12) are not used; not checked by a native speaker.
