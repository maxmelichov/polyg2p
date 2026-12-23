# Javanese (`jv`, also `jav`; Aksara Jawa: `jv-java`)

Rules in `data/rules/jv.rules` and `data/rules/jv-java.rules` (which includes the first). The variety is the Surakarta and
Yogyakarta standard: final and penultimate open `a` is `ɔ`, closed-syllable `ɪ ʊ ɛ ɔ`, final `k` is `ʔ`, dental `t d` against
retroflex `ʈ ɖ` (`th dh`). The slack voice of `b d ɖ dʒ ɡ` is not marked. Stress is on the penult, on the last syllable when the
penult is `ə`; Javanese stress is weak and not contrastive.

The Latin spelling often leaves the accents of `é è` out; plain `e` is read `ə` except in a list of 540 frequent words from the
Google lexicon (CC BY 4.0, see NOTICE). The aksara file reads taling and pepet as written.

Borrowed words and names keep their last `a`, as in the lexicon: those with `f v z x q sh` (`Afrika`, `Florida`), those in `-ea -oa -era -ora
-ema -oma -ola -ona -nnya` (`Korea`, `Roma`), and a list of countries and cities (`Amerika`, `Kanada`; the words of the test part are left out). On the final `a` of the 5,543
dev words of the whole lexicon that end in `a` this is right in 3,579, before in 2,855. `c` at the end of a word or before a stop, a nasal or `s`, and `ck`, are
`k` (names; no native word has them).

`5-10 km` is read with `nganti`, `Bab II` and `abad XX` with the number words, `upm. dr.` in full.

Sources: "Pedoman Umum Ejaan Bahasa Jawa Huruf Latin yang Disempurnakan" (Balai Bahasa Yogyakarta, 2011, https://archive.org/details/PUEBJ-2011: numbers, abbreviations); Wikipedia "Javanese language", "Javanese orthography", "Javanese script"; Google language-resources `jv/data/lexicon.tsv`.

## Scores

The Latin file is scored on the entries of the Google language-resources Javanese lexicon that occur in running Javanese text (jv Wikipedia, 8 times or more, lower case); the whole lexicon is mostly foreign names. The `[words]` table was made from the dev part of that lexicon, so its dev score is not a measure of the rules; the test words were left out of the table.

`tools/eval_rules.py jv`, split by sha256 of the word, test scored once (2026-12-22). `broad` folds notation only, `lang` also the pairs of
`tools/collapse_jv.py`; word accuracy / phone error rate. The two `jav_freq.tsv` rows are from before the rules for a last `a` in borrowed
words and for `c`, `ck` above, and were not measured again.

| gold | split (words) | system | broad | lang |
|---|---|---|---|---|
| jav_freq.tsv | dev (3945) | polyg2p | 72.2% / 4.8% | 96.6% / 0.8% |
| jav_freq.tsv | test (988) | polyg2p | 61.5% / 7.3% | 84.4% / 3.3% |
| jav_java_broad (Aksara Jawa) | dev (982) | polyg2p | 74.0% / 5.8% | 89.0% / 2.6% |
| jav_java_broad (Aksara Jawa) | test (258) | polyg2p | 77.5% / 5.4% | 88.4% / 2.9% |

## Known gaps

* Aksara Jawa is written without spaces; a run of signs is read as one word (final `a` inside it stays `a`, one stress).
* Plain `e` for `é/è` in words outside the list; Indonesian loans keep final `a`, native words have `ɔ` (`sasana`).
* The rule for a last `a` after `e`, `o` and in `-era -ora -ema -oma -ola -ona` also takes native words that are not in the table: `rema`,
  `lema`, `poma`, `rona`, `ndora`, and verbs in `-a` after `e`, `o` (`gawea`, `ngonoa`) end in `a`, while `lungaa` ends in `ɔ`. The spelling gives
  no cue; the dev words of the lexicon in `-ea`, `-oa` are names and loans.
* Medial `ʔ` for `k` before a suffix is by rule (`apike` ʔ); loans in `-an` keep `k`.
