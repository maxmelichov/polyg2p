#!/usr/bin/env python3
"""data/id_e.tsv: Indonesian words whose e / ə the rules of src/id.rs get wrong, one letter per written e.
Source: schwa_dict.csv of g2p-id (Wikidepia, MIT, https://github.com/Wikidepia/g2p-id), where ê is the schwa.

The list is wrong on some everyday words (merah, desa), so words that wordfreq knows as common are left to the rules, and no word is taken
against ipa-dict's ma.txt (MIT, https://github.com/open-dict-data/ipa-dict).

usage: id_e.py schwa_dict.csv ma.txt G2P_BINARY > data/id_e.tsv   (needs wordfreq; the binary without this table: POLYG2P_ID_E=0)
"""
import collections, csv, os, subprocess, sys
from wordfreq import word_frequency

rows = {w: p for w, p in list(csv.reader(open(sys.argv[1], encoding="utf8")))[1:] if w.isascii() and w.isalpha() and w.islower() and "e" in w}
words = sorted(rows)
marks = lambda p: "".join("@" if c == "ə" else "e" for c in p if c in "eɛə")
second = collections.defaultdict(set)
for l in open(sys.argv[2], encoding="utf8"):
    w, p = l.rstrip("\n").split("\t")
    second[w] |= {marks(x) for x in p.split(",")}
out = subprocess.run([sys.argv[3], "id"], input="\n".join(words) + "\n", capture_output=True, text=True, env={**os.environ, "POLYG2P_ID_E": "0"}).stdout.split("\n")
print("# Indonesian words whose e (e) or ə (@) the rules get wrong; from schwa_dict.csv of g2p-id (Wikidepia, MIT), without common words and what ipa-dict (MIT) contradicts; built by tools/id_e.py")
for w, p in zip(words, out):
    want = "".join("@" if c == "ê" else "e" for c in rows[w] if c in "eêéè")
    if w in second and want not in second[w] or word_frequency(w, "id") > 3e-7:
        continue
    if len(want) == w.count("e") and want != marks(p):
        print(w, want, sep="\t")
