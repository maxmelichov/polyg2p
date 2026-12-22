# Sassarese (`sdc`)

Status: indicative. Rules in `data/rules/sdc.rules`: the official spelling of Sassari (2022). `lth rth sth` are `ɬt`, `ldh rdh sdh` `ɮd`, `lch rch sch` `xx`,
`lgh rgh sgh` `ɣɣ`; z is `ts` at the start and after a consonant, long `dz` between vowels, zz long `ts`. Stress: the written accent, else the penult.

Sources: Comune di Sassari, "Standard ortografico sassarese" (letter table with IPA, number table); Wikipedia (it) "Lingua sassarese".

**Score.** WikiPron `sdc_latn_broad`, development part (260 words, 2026-12-22): 95.0%, 1.2% phone errors; without the folds of
`tools/collapse_sdc.py` 62.3%, 8.7%. The folds are the optional accents (open or closed e o), dd as `dd` or `ɖɖ`, b as `b` or `β`, automatic length and glides.

## Known gaps

* A stressed e o without an accent is read open, which is the rule of the standard; texts that leave the accents out are then sometimes wrong.
* z is voiced after n in some words (canzoni, Bainzu) and s, f may be voiced between vowels; the spelling does not show it. No `%` word.

**Test.** Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **90.2%** of 61 words, 1.9% phone errors (without the folds of `tools/collapse_sdc.py`: 73.8%).
