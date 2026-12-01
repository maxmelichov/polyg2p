"""Smoke test for an installed polyg2p wheel.

usage: python smoke.py <data_dir|-> <expected.tsv>   ('-' = no data folder)

expected.tsv rows are lang<TAB>text<TAB>ipa. Every text is phonemized one by one and
in one batch per language; both must equal the expected ipa exactly.
"""
import sys
from collections import defaultdict

import polyg2p
from polyg2p import Phonemizer

data, expected = sys.argv[1:3]
p = Phonemizer(None if data == "-" else data)
rows = []
with open(expected, encoding="utf-8", newline="\n") as f:
    for line in f:
        line = line.rstrip("\n")
        if line and not line.startswith("#"):
            rows.append(tuple(line.split("\t")))
bad = 0
by_lang = defaultdict(list)
for lang, text, want in rows:
    got = p.phonemize(text, lang)
    by_lang[lang].append((text, want))
    if got != want:
        bad += 1
        print(f"MISMATCH [{lang}] {text}\n  want: {want}\n  got:  {got}")
for lang, items in by_lang.items():
    batch = p.engine.phonemize_batch([t for t, _ in items], lang)
    for (text, want), got in zip(items, batch):
        if got != want:
            bad += 1
            print(f"BATCH MISMATCH [{lang}] {text}\n  want: {want}\n  got:  {got}")
print(f"{polyg2p.__file__} data={data}: {len(rows)} rows, {bad} mismatches")
sys.exit(1 if bad else 0)
