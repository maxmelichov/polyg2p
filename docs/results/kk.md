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

* No Russian-loan phonology (akanye, gemination loss, final reduced vowels): loans are read as written.
* и is `ɪ` (the gold has no glide); the diphthong and the narrow vowel allophones are not written.
* Stress rule is read off espeak's output on a sample, not from a source on Kazakh prosody.
