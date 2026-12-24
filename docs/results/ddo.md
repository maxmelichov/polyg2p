# Tsez (`ddo`)

Rule file `data/rules/ddo.rules`. Kidero dialect in the Cyrillic spelling proposed by Alekseev (1993). **Status: indicative** (tiny gold list).
Phonemic: laterals лъ `ɬ`, лӏ `tɬ`, кь `tɬʼ`, uvulars хъ `qχ`, къ `qʼ`; a palochka after a vowel is pharyngealisation (къаӏно `qʼaˤno`); в after a
consonant is labialisation.

Stress is not described in the sources; the file puts it on the last syllable but one, the default of the sister language Hunzib. All
Wiktionary dev entries (two syllables) agree.

Sources: Wikipedia "Tsez language", the Intercontinental Dictionary Series (ids.clld.org, CC BY 4.0), H. van der Hulst, Word accent systems in the languages of Europe;
numerals to 200 and 1000: S. Kodzasov in Chan's "Numeral Systems of the World's Languages" ("Dido"; `сийоцӏи` 11, `хъу` 20,
`хъуно сис` 21); the joining forms after hundreds and thousands are from Wikipedia "Tsez language".
No word for a million was found: from 1,000,000 on the digits are read.

Gold: `wikt_ddo` (Wiktionary, evaluation only), split by sha256(word) % 5; test scored once, 2026-12-22. No espeak-ng voice.

| set | words | word acc broad | PER broad |
|---|---|---|---|
| dev | 13 | 61.5% | 12.8% |
| **test** | 3 | 66.7% | 8.3% |

Latin letters typed inside a Cyrillic word are read as the Cyrillic ones; a word all in Latin letters is read as Latin.
