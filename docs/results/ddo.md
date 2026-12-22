# Tsez (`ddo`)

Rule file `data/rules/ddo.rules`. Kidero dialect in the Cyrillic spelling proposed by Alekseev (1993). **Status: indicative** (tiny gold list).
Phonemic: laterals лъ `ɬ`, лӏ `tɬ`, кь `tɬʼ`, uvulars хъ `qχ`, къ `qʼ`; a palochka after a vowel is pharyngealisation (къаӏно `qʼaˤno`); в after a
consonant is labialisation.

Stress is not described in the sources; the file puts it on the last syllable but one, the default of the sister language Hunzib. All
Wiktionary dev entries (two syllables) agree.

Sources: Wikipedia "Tsez language", letter chart of Omniglot, H. van der Hulst, Word accent systems in the languages of Europe;
numerals: languagesandnumbers.com, whose examples 333 and 3345 are reproduced exactly.

Gold: `wikt_ddo` (Wiktionary, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad |
|---|---|---|---|
| dev | 13 | 61.5% | 12.8% |
| **test** | 3 | 66.7% | 8.3% |
