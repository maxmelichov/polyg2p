# Test hygiene

Three roles per evaluation file: **train**, **dev** (look as often as needed), **test** (locked by sha256, scored once per work line).

* `tests/locked/MANIFEST.tsv` lists every `tests/*.tsv` with its sha256 and role. Append-only: an edited file gets a new row, never a changed one.
* `tests/locked/LOOKS.tsv` gets one row per scoring of a `test` file. A second score turns the file into dev and a new test is cut. A file is known by its sha256 (a word list by the sha256 of its words), not by its path; paths are written relative to the folder that holds the gold folder. `tools/eval_rules.py --split test` refuses words that have a row.
* `cargo test --test locked_manifest` fails on an edited locked file, an unlisted `tests/*.tsv`, a manifest line changed since `origin/main`, or a `test` file with two looks. Paths that start with `/` are external sets, hashed when present.
* Rules, list entries, thresholds and per-word switches are chosen on dev only. A test failure is never copied into a table or a training seed.
* Agreement with another G2P is reported as "agreement with <name>", not as accuracy.
* An erroneous manifest row is never edited or deleted (the append-only check would fail). Append a corrected row; the check treats a row whose path column is a path and whose hash column is 64 hex digits (swapped columns) as void. Done once: the two Slovenian stress rows of 9964467.
* A pin for a removed rule is retired, not deleted: its file stays (hash unchanged) and gets a new manifest row whose note says RETIRED. Done for `tests/en_read_cases.tsv` when the English keyword rules were removed.
