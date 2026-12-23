# Kazakh (`kk`)

Rules only (`src/kk.rs`), Cyrillic script, no lexicon. A letter table in espeak-ng's `kk` notation,
back/front harmony only for the dark vs light `л`, `у` as `w` next to a vowel, a word-initial е as
`je`, and espeak's stress placement (last syllable, or the syllable before the first ы).

## Accuracy vs Wiktionary (WikiPron `kaz_cyrl_narrow.tsv`): weak evidence

`tools/eval_acc.py kk --words` on the 1 626 all-Kazakh-letter headwords, with `tools/collapse_kk.py`
(folds ɑ ɑ̝ ɐ, the reduced vowels, voicing/aspiration, palatalised and dark laterals, the
ж-variants). The gold is small, narrow, lists dialect/speaker variants per word and is mostly loan
words and names, which it transcribes with Russian-style vowel reduction and simplified geminates
(`акустика`, `аллельаралық` -> `alelaraləq`). It does not isolate native vocabulary.

| set | polyg2p word acc | PER | espeak word acc | PER |
|---|---|---|---|---|
| all Kazakh-letter headwords (1 626, uniform) | 41.6% | 14.3% | 35.1% | 21.1% |

Treat the accuracy as unmeasured for native words: both systems are far below the ceiling and the
difference is within what the gold's variant noise can produce. A native-word check was done by
hand against espeak (`қазақстан`, `сәлем`, `жақсы`, `жұмыс`, `қыз`, `мектеп`, `кітап`: all agree with
espeak's symbols and stress; see the unit tests).

## Known gaps

* и is `ɪ` (the gold has no glide); the diphthong and the narrow vowel allophones are not written.
* Stress rule is read off espeak's output on a sample, not from a source on Kazakh prosody.

## 2026-12-22: Wiktionary IPA with stress marks

The WikiPron files drop the stress marks, so stress was unmeasured until now. This set is the IPA of the Kazakh entries of en.wiktionary
(kaikki.org dump, CC BY-SA, evaluation only, not in the repository), split by sha256(word) % 5: bucket 0 is test, scored once on this date,
the rest is dev, which the rules were tuned on. Words: through `tools/collapse_kk.py`. Stress: position of the stressed vowel, words of two
or more syllables whose entry marks it. Where this section and the text above disagree, this section is the current state.

| set | system | words right | stress right |
|---|---|---|---|
| dev (1,596 words, stress on 1,337) | before | 59.7% | 56.1% |
| dev (1,596 words, stress on 1,337) | after | 63.7% | 94.5% |
| dev (1,596 words, stress on 1,337) | espeak-ng | 61.6% | 47.5% |
| test (421 words, stress on 337) | before | 58.9% | 53.4% |
| test (421 words, stress on 337) | after | 63.7% | 94.7% |
| test (421 words, stress on 337) | espeak-ng | 61.5% | 48.1% |

espeak's notation was kept where the phonemic transcription of McCollum & Chen, "Kazakh" (JIPA 51, 2021) agrees. New rules: the reduced vowels,
the glides of и у, voicing and place assimilation across suffixes, unstressed person endings, and the stress of Russian loans from the Russian
dictionary of the data directory. The gold is small, narrow and mixed, with many Russian loans and names. `collapse_kk.py`
folds more variants than before, so the WikiPron number of the older table is not comparable; with the new collapse the old engine scores
66.2% / 52.0% (frequent words / all) and the new one 76.8% / 55.4% (espeak 76.0% / 53.1%). Since 2026-12-23, with loans read as in Russian: 87.6% / 75.6%.

## Ordinals and square units (2026-12-23)

`1000-шы`, `2-ші` are ordinals (мыңыншы, екінші), and so is a Roman numeral before ғасыр. `шаршы км` is read шаршы километр.
Source: Unicode CLDR (`common/rbnf/kk.xml`, `common/main/kk.xml`).

## 2026-12-23: Russian loans, abbreviations

- A Russian loan is said as in Russian: `команда` kɑmˈɑndə, `коммунизм` kəmunˈizm (K. Küderinova, Baitursynuly Institute of Linguistics: "каманда", "камунизм" are the present norm;
  tengrinews.kz/kazakhstan_news/kampiuter-emes-komputer-latyn-alipbiimen-birge-qazaqtyn-370875). Unstressed о а is `ɑ` at the start and before the stress, else `ə`; unstressed
  е я is `ɪ`; a double consonant is one. A loan is known by its letters, its ending or the Russian dictionary of the data directory.
- Unstressed: the plural person endings -амыз -ймыз -йсыз -сыңдар -сыздар, -дай after a stem of two syllables, and the request -шы (kk.wikipedia.org "Екпін").
- Capitals without a vowel are read by their letters, the names in ы, but к г as кі гі: `ҚР` қы ры, `ЖШС` жы шы сы, `ҚҚС` қы қы сы; `БАҚ`, `СІМ` are words
  (resmihat.kz, "Қысқартылған сөздерді қолдану"). It was `qɾ`.

| WikiPron narrow + broad, dev (1,604 words) | words right |
|---|---|
| before | 63.5% |
| after | 81.1% |

The word list writes the same reduction, so it agrees with the source; most of the 19 words lost end in -тор, -ор.
