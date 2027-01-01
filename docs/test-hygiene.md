# Test hygiene

Three roles per evaluation file: **train**, **dev** (look as often as needed), **test** (locked by sha256, scored once per work line).

* `tests/locked/MANIFEST.tsv` lists every `tests/*.tsv` with its sha256 and role. Append-only: an edited file gets a new row, never a changed one.
* `tests/locked/LOOKS.tsv` gets one row per scoring of a `test` file. A second score turns the file into dev and a new test is cut. A file is known by its sha256 (a word list by the sha256 of its words), not by its path; paths are written relative to the folder that holds the gold folder. `tools/eval_rules.py --split test` refuses words that have a row.
* `cargo test --test locked_manifest` fails on an edited locked file, an unlisted `tests/*.tsv`, a manifest line changed since `origin/main`, or a `test` file with two looks. Paths that start with `/` are external sets, hashed when present.
* Rules, list entries, thresholds and per-word switches are chosen on dev only. A test failure is never copied into a table or a training seed. The exceptions are the words in `SEEN` (`tools/test_words.py`), explained below; locked scores leave them out.
* Agreement with another G2P is reported as "agreement with <name>", not as accuracy.
* An erroneous manifest row is never edited or deleted (the append-only check would fail). Append a corrected row; the check treats a row whose path column is a path and whose hash column is 64 hex digits (swapped columns) as void. Done once: the two Slovenian stress rows of 9964467.
* A pin for a removed rule is retired, not deleted: its file stays (hash unchanged) and gets a new manifest row whose note says RETIRED. Done for `tests/en_read_cases.tsv` when the English keyword rules were removed.
* A list too small to keep words apart (fewer than about 25) is not split: the page says so and gives "k of n words", without a score in `docs/languages.md`.
* Lists of 2026-12-22 (`tools/cldf_gold.py`, `wikt_appendix_gold.py`, `concept_gold.py`, `pairs_gold.py`): to learn the format of the sources, about a dozen rows of each were
  printed before they were split, test words among them (NorthEuraLex vep sma smj smn; Johansson et al. ay cbi guc one pbb qui sux zun; IE-CoR bho cu mag
  pal peo sog txb xcl xto; the first rows of tok). No rule was made from them. The Papiamento list was seen whole and has no held-out part.
* `tools/compare_espeak.py` and `eval_rules.py --blind` read development words only.

## Tables that had seen test words (found 2027-01-01)

The test words of a WikiPron list are those with sha256(word) % 5 = 0. Some tables of counts were built from whole lists, before that rule or without it:

* `data/it_open.tsv`, `it_suffix.tsv`, `pt_open.tsv`, `uk_suffix.tsv`, `uk_stem.tsv` (in the package since 2026-10-23), `ca_open.tsv`, `nl_eren.tsv` (since 2026-10-28):
  counted again on 2027-01-01, first without the test words. That made the program worse for its users: test words are a fifth of the vocabulary, and their readings went
  wrong (Ukrainian *розвиток*, Italian *cadavere*), which no comparison that leaves test words out can show.
* So two sets exist. **What ships** (`data/`) is counted from all words. **What is scored** is built by `tools/held_out_build.py` with tables that never saw a test word
  (`tools/count_tables.py --held-out`). `tools/eval_rules.py --split test` refuses the shipped program for it, pt, pt-pt, ca, nl, uk; `tools/eval_acc.py` says that its number is not held
  out. The counting tools read the gold of test words and print none of it. No setting of theirs is chosen by test words.
  On held-out words the stress of Ukrainian falls from 88% to 70%, the open and closed vowels of the other languages by about a point: that part of the old figures was the leak.
* Four test words are listed by hand all the same, because polyg2p says them itself or a test had pinned them: Portuguese *doze* and *exceto*, Catalan *agost*, Italian *decima*.
  Locked scores of these languages leave them out (`left_out` in `tools/test_words.py`).
* A comparison that leaves the test words out cannot show that one of them got worse. On 2027-01-01 the changed words were therefore also read by their frequency in
  sentences of Tatoeba, by what polyg2p says and not by the word lists. Portuguese *melhor* and *desde*, Catalan *tothom* and Russian *лени* had got worse. They were
  looked up in Wiktionary (лени is the plain case form of лень) and are right again; locked scores leave them out. Polish *zignorować*, *clić* and *clę* are left out too: their reading was seen or they are listed by hand.
* 11 frequent Ukrainian words (`SEEN` in `tools/test_words.py`): on 2027-01-01 their stress was looked up in an online dictionary and listed by hand. The rows were removed again the
  same day, because that dictionary gives no licence for its material; the program reads these words as version 0.3.0 did, some of them wrong. But their stress has been
  seen, so locked scores still leave them out. Italian *proroga* was looked up in the Italian Wiktionary, is listed by hand and is left out too.
* *David* is listed by hand as a word of Portugal itself (`tools/english_in/portugal.py`), so that it is not read as English; locked scores of pt-pt leave it out.
* Italian *scopo*, *spera* and *devono* were set by hand on 2027-01-01 after the page images of Petrocchi's dictionary, *barzellette*, *gliela* and *gliene* led to two rules, *osano*, *arlette* and *paillette* are listed by hand, *coglielo*, *togliene*, *svegliela*, *pigliela*, *castigliane*, *fogliale* and *gliali* shaped the rule for imperatives in *-gliere*, *-gliare*, and locked scores leave them out. WikiPron was not looked at for them. The rule for plurals in *-ette* also moves the test words *fossette* and *villette*. Images of other test words were seen
  in the same check (`docs/results/it-petrocchi.tsv`); nothing was set from them.
* Italian *collega*: its two WikiPron readings were printed by mistake on 2027-01-01 beside those of *collego*. Nothing was made from them; locked scores leave the word out.
* Eleven test words are listed by hand, or had a rule made for them, since a model reads the unlisted words of Danish and Swedish (2027-01-01): Danish *aab*, *baseballhold*, *blinkede*, *minogue*, *og*, *podcasten*, *slugte*,
  *slugten*, Swedish *inuti*, *kukeliku*, *queen*. They were found in the output for sentences, without a look at the word lists; locked scores leave them out.
* Fourteen Ukrainian test words stand in the noun classes of `tools/uk_hrinchenko.py` (2027-01-01), as the grammar of Smal-Stockyj prints them there: *байка*, *вовк*, *календар*, *качка*, *ключ*, *курка*, *ластівка*, *муравель*, *нитка*, *образ*, *свічка*, *сіно*, *хата*, *щітка*.
  The class sets the stress of their case forms. No word list was looked at for them; locked scores leave them out.
* Thirteen more Ukrainian test words were seen in the program's output for sentences and led to an entry of `MODERN` in `tools/uk_holoskevych.py` or to a rule: *дорогу, добру, музики, здорові, старші, волю, замку, сімей,
  сільське, військові, радий, хочеться, правильно*. No list was looked at for them; locked scores leave them out.
* `MODERN` leaves out whole paradigms and word beginnings, so it also moves other forms of its words, test words among them, that nobody looked at one by one: 28 of its 162 fully spelled forms
  are in the test bucket and 9 of them in `SEEN`, and 49 more patterns are open at the end.
* `data/uk_hrinchenko.tsv`: 1,327 of its 6,387 rows are test words, and so are 167,566 of the 839,214 forms of `data/uk_hrinchenko_forms.tsv` and 115,706 of the 577,695 of `data/uk_holoskevych_forms.tsv`, which hold whole dictionaries. The stress
  is Hrinchenko's or Holoskevych's and not that of the word lists, but which rows the first file has depends on counts over Wiktionary. The held-out build leaves the test words out of these files, and out
  of `data/it_petrocchi.tsv`.
* `data/en_gb_lex.tsv` (British English): every form comes from Britfone, but the UK list of WikiPron, test words included, confirmed or rejected entries. A score on
  that list is therefore not independent.
* Japanese readings of 2026-12-31 (`data/ja_readings.tsv`): the script that searched Tatoeba, ROHAN and Common Voice sentences for wrong readings opened the locked odd-numbered
  JSUT sentences (`jsut.test.tsv`, a local file) once, to leave their texts out of the search. It read the text column only; nothing was printed or scored. The plain
  Tatoeba and Common Voice sentences of that search may include texts of `ja_cv_test`; no label of it was opened.

Scores published earlier with those tables are too high.
