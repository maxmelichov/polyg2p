# Dhivehi, Maldivian (`dv`)

Rule file `data/rules/dv.rules`, Malé standard, Thaana script. Every vowel is written; the rules are about the consonants:

* `އް` is the length of the next consonant (`ދައްކަނީ dakkaniː`) and `ʔ` at the end; `ށް` stays `ʂ`, `ތް` `t`;
* `ނ` without a sign is the short nasal of a prenasalised stop (`ކަނޑު kaɳɖu`), written as nasal + stop as in our Sinhala,
  because the raised letters are not in the symbol set;
* the dotted letters of Arabic words keep their Arabic value (`ޙ ħ`, `ޠ tˤ`, `ޤ q`).

Sources: en.wikipedia.org Maldivian_language and Thaana (read 2026-12-22): sounds, the prenasalised stops, the dotted
letters. އް and the stress are checked only on the dev part of the gold (which has no stress). Number words:
C. Reynolds and B. Cain in E. Chan, "Numeral Systems of the World's Languages" (the decimal 60 to 90), Wiktionary for the
spelling; 31 and up are put together as tens and units. އަދި and ޑޮލަރު as in the UDHR and Wiktionary.

| WikiPron `div_thaa_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 1 212 | 55.7% / 96.9% | 14.3% / 0.7% |
| **test** (one look) | 328 | **57.9% / 97.6%** | **13.7% / 1.0%** |

`lang` (`tools/collapse_dv.py`) merges the signs on which the transcribers differ: `a/ə` for the one open vowel, the apical
mark on `s z`, `ʋ v w`, the three ways to write a long consonant, and the raised nasals. espeak-ng has no Dhivehi voice.

Known gaps: final `ށް ތް` are often a glottal stop in speech (general knowledge, no source read), which the file does not do
because the gold does not; the decimal point (`ޕޮއިންޓް`) and per cent (`އިންސައްތަ`) follow
dv.wikipedia.org, which writes 5.4% out; there is no word for minus and for 10 000 000, for want of a source;
the older counting words (base 12) are not used; not checked by a native speaker.

Scored once at commit 4c61ac6; changed since: 70 is read `haiddiha` (Reynolds and Cain in Chan) and the word for 10 000 000 is gone; words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 96.9% -> 96.9%. Test not rerun.
