# Kurukh, Oraon (`kru`)

Rule file `data/rules/kru.rules`, Devanagari.

* `ख़` is `x`; the vowels are `a i u e o`, short and long; `ऐ औ` are `ai au`.
* The inherent vowel is dropped at the end, between VC and CV, and in front of the infinitive `-ना` (`अलखना alkʰnaː`).
* `ए ओ` are long, short before two consonants (`ओल्दना oldnaː`), but long in infinitives with one stem consonant (`एकना eːknaː`).
* Two vowels are kept apart by a glottal stop (`हेएना heːʔeːnaː`); `व` after `a` closes a diphthong (`दव dau`).

Sources: en.wikipedia.org Kurukh_language (read 2026-12-22) for the sounds. Number words: M. S. Andronov in E. Chan, "Numeral
Systems of the World's Languages". The rules for lost vowels, for `ए ओ` and for the glottal stop are not from a description:
they are regularities of the dev part of the gold.

| WikiPron `kru_deva_narrow`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 150 | 79.3% / 93.3% | 8.7% / 1.8% |
| **test** (one look) | 37 | **75.7% / 91.9%** | **11.1% / 1.8%** |

`lang` (`tools/collapse_kru.py`) writes a long consonant (`nː`) as two. espeak-ng has no Kurukh voice.

Known gaps: short `e o` in some longer words (`पोखारी pokʰaːɾiː`); no words for symbols, the decimal point and 100 000, for want of
a source; the many speakers who count in Hindi; the first-syllable stress is an assumption; no running text was available for
a check; the Tolong Siki script is not covered. Not checked by a native speaker.
