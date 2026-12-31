# Estonian (`et`)

Rules only (`src/et.rs`, no lexicon, no model). Stress on the first syllable but for loans; a doubled vowel
or consonant is `ː`; `õ ä ö ü` = `ɤ æ ø y`; `ng` = `ŋɡ`, `nk` = `ŋk`.
An ordinal written `N.` before a lower-case word is read as an ordinal in the case of the year word or month
name after it (`2005. aastal` *kahe tuhande viiendal aastal*, `5. mail` *viiendal mail*), else in the nominative.

## Accuracy vs Wiktionary (WikiPron `est_latn_broad.tsv`)

Through `tools/collapse_et.py`. WikiPron marks quantity degrees only inconsistently (`aabits`
and `Eesti` carry no length, `maa` and `kapp` do), so the collapse drops **all length**, palatalisation
and the lenis marks; the scores say nothing about quantity. Quantity degree 3
is not in the spelling and is not marked by the module.

| set | word acc | PER |
|---|---|---|
| held-out 10% of the gold words (md5 of the word, 280 words, never used for a rule) | 99.3% | 0.11% |
| the other 90% (2 493 words) | 97.8% | 0.56% |
| all 2 773 gold words, uniform | 97.9% | 0.5% |
| espeak-ng on the same list (it marks length and palatalisation, which the collapse removes) | 24.1% | 19.7% |

The gold list has no lemma column; the split is by word. There is no stress mark in this gold;
see the end of the page for stress. The Wikipedia
page for Estonian phonology has no sample passage, so the passage check was not run.

Not done: overlong degree, stress of the later parts of compounds, secondary stress.

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Estonian entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_et.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (2,628 words, stress on 2,241) | before | 97.1% | 66.7% |
| dev (2,628 words, stress on 2,241) | after | 97.2% | 69.8% |
| dev (2,628 words, stress on 2,241) | espeak-ng | 23.3% | 65.7% |
| test (611 words, stress on 519) | before | 96.4% | 68.0% |
| test (611 words, stress on 519) | after | 96.6% | 69.6% |
| test (611 words, stress on 519) | espeak-ng | 24.7% | 65.7% |

Loans are stressed on a later long vowel or a loan ending (baleriin bɑlerˈiːn; restoran keeps rˈestorɑn), and l n s t are palatalised before i j.
The set above counts a diphthong as two vowels in some entries, so a second check uses Eesthetic v1.0.5 (paradigms with a phonemic form,
CC BY-SA 4.0, evaluation only; one analysis per word, same split rule):

| set | system | stress, all | stress, compounds | stress, other words | palatalisation P / R |
|---|---|---|---|---|---|
| dev (38 171) | before | 88.4% | 96.0% | 87.0% | - |
| dev | after | 95.7% | 88.7% | 96.9% | 84.4% / 59.5% |
| dev | espeak-ng | 93.1% | 77.7% | 95.9% | 42.3% / 71.3% |
| test (19 086) | before | 88.7% | 96.2% | 87.4% | - |
| test | after | 95.9% | 88.5% | 97.2% | 85.0% / 58.1% |
| test | espeak-ng | 93.4% | 77.5% | 96.3% | 44.4% / 72.9% |

**Compounds got worse**: the main stress moves to a second member that is a loan with a long vowel (sideministeerium, välisinvesteering) or a
native stem missing from the list of second members (telesaateist, lihatööstuseks). The first member should keep it.

The source gives 465 of the 32 332 other dev words two accents (š´okol`aad); the table counts the later one as the stress. Without these words
the figures are 87.8% before, 97.4% after, espeak-ng 96.5%. If the first accent is the main one, the new rule moved some of them wrongly
(right on 276, before 465).

Degree 3 stays unmarked: the spelling does not show it (kooli is the genitive in degree 2 and the partitive in degree 3).

## 2026-12-23

* *ng* is `ŋɡ` like every other *g*: *panga* `pɑŋɡɑ`, *pank* `pɑŋk` (Wikipedia "Estonian phonology": *panga* [pɑŋɡ̊ɑ]); before, the two were one.
  `tools/collapse_et.py` no longer folds *nk* with *ng*.
* *seitsekümmend, kolmkümmend* have the stress of a compound, on the first member; they were read as loans in *-end*.
* An acronym with an ending is spelled out: *NSA-na* `ˌenˌesˈɑːnɑ`.
* *sh* of names is `ʃ` at the ends of a word and before a consonant (*Shri, Bush, Bishkek*); between vowels it stays s + h, as in compounds.

## Numerals of rulers and centuries

`Karl XII` is kaheteistkümnes, `XXI sajandil` kahekümne esimesel sajandil, `I peatükk` esimene peatükk (`src/rulers.rs`); an ordinal agrees with aasta, sajand, klass,
peatükk, kuupäev, the months and other counted nouns in case, and stands in the genitive before -ni -na -ta -ga (`8. märtsini` kaheksanda, `2005. aastani` viienda;
it was read viiendani). Source, with these readings: Institute of the Estonian Language, "Arvukirjutus", https://www.eki.ee/wp-content/uploads/2024/03/Arvukirjutus.pdf.

## 2026-12-25: frequent words

- More loans have their stress on a later syllable (`professor`, `poliitika`, `politsei`, `šokolaad`, `restoran`, `programm`, `miljon`); list `LOANS`.

## 2027-01-01: words, short forms and loans

- English words in Estonian sounds.
