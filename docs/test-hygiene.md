# Test hygiene

Three roles per evaluation file: **train**, **dev** (look as often as needed), **test** (locked by sha256, scored once per work line).

* `tests/locked/MANIFEST.tsv` lists every `tests/*.tsv` with its sha256 and role. Append-only: an edited file gets a new row, never a changed one.
* `tests/locked/LOOKS.tsv` gets one row per scoring of a `test` file. A second score turns the file into dev and a new test is cut. A file is known by its sha256 (a word list by the sha256 of its words), not by its path; paths are written relative to the folder that holds the gold folder. `tools/eval_rules.py --split test` refuses words that have a row.
* `cargo test --test locked_manifest` fails on an edited locked file, an unlisted `tests/*.tsv`, a manifest line changed since `origin/main`, or a `test` file with two looks. Paths that start with `/` are external sets, hashed when present.
* Rules, list entries, thresholds and per-word switches are chosen on dev only. A test failure is never copied into a table or a training seed.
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

* `data/nl_eren.tsv` (Dutch verbs in -eren), in the package since 2026-10-28: rebuilt without the test words, `tools/nl_eren.py` leaves them out now.
* `data/en_gb_lex.tsv` (British English): every form comes from Britfone, but the UK list of WikiPron, test words included, confirmed or rejected entries. A score on
  that list is therefore not independent.

Scores published earlier for these on the test words are too high by an unknown, small amount.
* Japanese readings of 2026-12-31 (`data/ja_readings.tsv`): the script that searched Tatoeba, ROHAN and Common Voice sentences for wrong readings opened the locked odd-numbered
  JSUT sentences (`jsut.test.tsv`, a local file) once, to leave their texts out of the search. It read the text column only; nothing was printed or scored. The plain
  Tatoeba and Common Voice sentences of that search may include texts of `ja_cv_test`; no label of it was opened.
