# Talysh (`tly`)

Rule file `data/rules/tly.rules`. Northern Talysh in the Azerbaijani-style Latin alphabet; vowels `ɑ a e i ə o œ u ʏ` (`ə` the letter is
`a`, `ı` is `ə`). Final stress. Numbers. Sources: Schulze 2000, Wikipedia phonology table, numerals from W. Schulze in E. Chan, "Numeral Systems of the World's Languages" (Numeralbank copy), Wiktionary and Talysh Wikipedia (`milyon`).
The joining `vı` after a vowel (31 to 99, 101 up) is not in them and should be checked by a speaker; 0 is the Azerbaijani word. The Cyrillic alphabet of the newspapers is read
too (ru.wikipedia.org "Талышская письменность"); Persian-script Talysh is not.


**Score.** Reference: the ASJP lists (Wichmann et al. 2022, CC BY 4.0; they tell only seven vowels apart and write no length, tone or
glottalisation) with the spelling of Wiktionary (evaluation only), joined by meaning (`tools/concept_gold.py`), so some pairs are different
words or forms. Words with sha256 % 5 = 0 were kept apart and scored once (2026-12-22): **83.3%** of 6 words, 3.8% phone errors (without the
folds of `tools/collapse_tly.py`: 50.0%). On the other 22 (development part): 90.9%.
