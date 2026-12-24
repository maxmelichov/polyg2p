# Assamese (`as`)

Rule file `data/rules/as.rules`, standard of eastern Assam, Bengali-Assamese script. Eight vowels `i u ʊ e o ɛ ɔ a`,
one alveolar series for dentals and retroflexes, `চ ছ` = `s`, `জ য` = `z`, `শ ষ স` = `x` (`s` in clusters).

What the spelling does not show:

* the inherent vowel `ɔ`: dropped at the end after one consonant (`অসম ɔxɔm`), kept after a cluster and in the future
  ending `-িব` (`কৰিব koɹibɔ`), kept inside the word except before number, weekday and classifier second
  parts, the plural endings `-বোৰ -বিলাক -সমূহ -সকল` with or without a case ending (`দেশসমূহত dɛxxomuɦɔt`) and `-কৈ` (`আটাইতকৈ ataɪtkoɪ`);
* the case endings `ৰ ত ক লৈ ৰে` straight after digits belong to the number (`২০১০ৰ` = `দুই হাজাৰ দহৰ`)
* vowel harmony: `ɔ ɛ` are `o e` before a syllable with `i` or `u` (`কৰি koɹi`, `কৰে kɔɹɛ`), not across a cluster;
* `C্য` after a vowel is long with an i glide (`অন্য ɔɪnnɔ`), `C্ব` is long (`বিশ্ব bissɔ`).

Plural endings and `আটাইতকৈ`: en.wiktionary.org (-সমূহ, -সকল, -বিলাক are suffixes put after a whole word; read 2026-12-23).
Sources: en.wikipedia.org Assamese_language (read 2026-12-22): letter values, vowel harmony, the loss of the final ɔ.
What it does not give (conjuncts with ব and য, the values of য়, the stress) is general knowledge, checked only on
the dev part of the gold. Number words: AI4Bharat indic-numtowords (MIT). Symbols: Unicode CLDR; টকা and ঋণাত্মক as
in Tatoeba sentences, দশমিক as in CLDR Bengali.

| WikiPron `asm_beng_broad`, 2026-12-22 | n | word acc broad / lang | PER broad / lang |
|---|---|---|---|
| dev | 2 406 | 76.8% / 90.3% | 6.1% / 2.4% |
| **test** (one look) | 576 | **79.3% / 92.4%** | **5.8% / 2.4%** |
| espeak-ng `as`, test | 576 | 9.9% / 17.7% | 76.3% / 69.5% |

`lang` applies the harmony rule to both sides (`tools/collapse_as.py`): only part of the gold entries write it.

Known gaps: compound boundaries (`বিমানবন্দৰ` should be `bimanbɔndɔɹ`) and loans (`ইছলাম islam`) keep a medial `ɔ` that
speech drops; `ৱ` between vowels varies between `w`, `b` and nothing. Numbers have not been checked by a native speaker.

Scored once at commit 27e0e0e; changed since: the letter names and abbreviations are gone; words for symbols, decimal and minus that had been written
from memory now follow the sources above or are gone; dev 90.3% -> 90.3%. Test not rerun.

## 2026-12-23

* 11 to 18 and the hundreds keep the last vowel (`১১ ɛɡʱaɹɔ`, `১৭ xʊtɔɹɔ`, `১০০ ɛxɔ`, `২০০ duxɔ`), 19 to 50 end in s (`২০ bis`, `৪০ sɔllis`): D. Moral in E. Chan, "Numeral Systems of the World's
  Languages" (Numeralbank copy, Assamese). The words `এঘাৰ তেৰ পোন্ধৰ সোতৰ ওঠৰ এশ` in letters too; `বাৰ` in letters stays `baɹ` (day, turn).
* `স্ব` at the start of a word is s (`স্বৰ sɔɹ`, `স্বাধীন sadʱin`); `ɔ` falls before `ফ ঘ` that begin the second part of a compound (`নামঘৰ namɡʱɔɹ`) and before `-তকে`; `গুঁই ɡũi`.
* The pairs é/j and ó/o of `tools/collapse_as.py` never matched (the letters were decomposed before): 8 words of the gain below.

* Verb stems in `-ন্দ -ন্ধ` end in the consonant (`বান্ধ bandʱ`), read off 4 development words; Sanskrit words keep the vowel (`আনন্দ`).
* The loss of `ɔ` at the end of a word and at the joints of a word, and that it stays after ij and uj, is stated in en.wikipedia.org "Assamese language", Schwa deletion (after Sarma 2017). It also keeps ɔ after w; the word list does so in two words
  (`উৎসৱ`, `জীৱ`) and drops it in four (`অভাৱ`, `দেৱ`), so the file drops it. as.wikipedia.org "অসমীয়া বৰ্ণমালা" confirms the vowel after a cluster and after ং (`অংশ`).

Development words 90.3% -> 91.4% (1598 looked at 90.2 -> 91.5, 808 not looked at 90.6 -> 91.2). The scoring pairs alone give 90.4 and 91.1, so the word rules gained 17 words where they were read off and 1 elsewhere;
the numbers are not in the list. Of the rest, 4 in 10 are compounds and loans that lose a medial `ɔ`.

A nasal ই after উ is a syllable (`উঁই ũi`, `ভূঁই`): an order error had made it a glide. Development 91.4% -> 91.6%.
