# Crimean Tatar (`crh`, Cyrillic `crh-cyrl`)

Rule files `data/rules/crh.rules` (Latin alphabet of 1997) and `data/rules/crh-cyrl.rules` (alphabet of 1938, in use in Crimea).
Broad transcription of the standard language: `q ɣ ŋ x` from q ğ ñ h, â as `ʲɑ`, final stress except before the question
particle and the negation.

**Indicative**: WikiPron has no list and Wiktionary (`wikt_crh`, CC BY-SA, evaluation only) has 15 usable words. 2026-12-22, no fold:
dev 11 words 72.7% / 10.5% PER, test 4 words 75.0% / 10.0% PER, which decides nothing. `crh-cyrl` is unmeasured. The two files give the same reading of
article 1 of the Universal Declaration of Human Rights, and the letters follow the published correspondence table. The Cyrillic file
has to guess ö ü from the next syllable for о у (кой `kˈoj`, but койли `køjlˈi`); Russian loans with a soft second syllable go wrong
(политика), and so does a soft monosyllable written without ь.

espeak-ng has no voice for it.
