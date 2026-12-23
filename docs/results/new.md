# Newar, Nepal Bhasa (`new`)

Rule file `data/rules/new.rules`, Kathmandu standard, Devanagari. The spelling is close to the sound:

* the inherent vowel `ə` is always read, also at the end (`बला bəla`, `सल sələ`), and is `ɔ` after `w` (`वचु wɔt͡ɕu`);
* visarga is length (`पलः pələː`), anusvara a long nasal vowel (`पतिं pətĩː`), chandrabindu a short one;
* a vowel with `य्` is a long front vowel (`भाय् bʱæː`, `फय् pʰɛː`, `क्वँय् kwɔ̃ɛː`);
* `ई ऊ` are long, the other vowels short; `श ष` = `s`, `ण` = `n`; `म्ह न्ह ल्ह` are breathy sonorants.

Sources: en.wikipedia.org Newar_language (read 2026-12-22): sounds. The values of visarga, anusvara and य after a
vowel and the stress are checked only on the dev part of the gold. Number words: omniglot.com for the counted forms
with the classifier -गू, the tens, 100 and 1000; 200 and 2000 (bound root + सः, द्वः) as in A. Hale's list in E. Chan,
"Numeral Systems of the World's Languages", the other multiples in the same way. Decimal, minus and the symbols have no
source of their own: the Nepali words of Unicode CLDR.

| WikiPron `new_deva_narrow`, 2026-12-22 | n | word acc | PER |
|---|---|---|---|
| dev | 328 | 98.8% | 0.3% |
| **test** (one look) | 88 | **96.6%** | **1.2%** |

espeak-ng has no Newar voice. Zero (`शून्य`), 100 (`सछि`), `दशमलव` and `प्रतिशत` as in the text of new.wikipedia.org. Known gaps: Hindi and Nepali loans that drop the last `ə` (`भूगोल bʱuːɡol`); the multiples of
100 and 1000 beyond 200 and 2000 follow the pattern of these two and have not been checked by a native speaker.

Scored once at commit c53cab5; changed since: words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 98.8% -> 98.8%. Test not rerun.
