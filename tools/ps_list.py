# /// script
# requires-python = ">=3.10"
# ///
"""ps-read.tsv: the words that the Pashto model misreads, alone or inside a run of words (tools/ps_rows.py --all makes the
lexicon, lex.json), of the dictionary words, their given forms, the regular inflected forms of
those with many senses and examples, and all function words. A regular form that two words could have is left to the model.
usage: uv run tools/ps_list.py lex.json ps.g2p OUT.tsv   env: G2P_CLI (binary)"""
import collections
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
CLI = os.environ.get("G2P_CLI", os.path.join(HERE, "..", "target", "release", "g2p"))
COMMON = 3  # senses and examples of the dictionary entry whose regular forms are listed


def read(lines, data):
    env = dict(os.environ, POLYG2P_RULES=os.path.join(HERE, "..", "data", "rules"))
    return subprocess.run([CLI, "ps", "--data", data], input="\n".join(lines), capture_output=True, text=True, check=True, env=env).stdout.split("\n")


def main():
    lex = json.load(open(sys.argv[1], encoding="utf8"))
    # (a word with several readings has the one with the most senses and examples: the model was trained on it alone, too)
    words = {w: v[2] for w, v in lex.items() if (v[0] != "ending" or not v[3] and v[4] >= COMMON) and " " not in w and len(w) > 0}
    with tempfile.TemporaryDirectory() as t:
        os.makedirs(t + "/none"), os.makedirs(t + "/model")
        shutil.copy(sys.argv[2], t + "/model/ps.g2p")
        ws = list(words)
        want = dict(zip(ws, (x.strip() for x in read(words.values(), t + "/none"))))
        got = dict(zip(ws, (x.strip() for x in read(ws, t + "/model"))))
        bad = {w for w in ws if want[w] != got[w]}
        n = [len(bad)]
        ws = [w for w in ws if lex[w][0] != "ending"]  # (the regular forms: only when misread alone)
        rng = random.Random(3)
        for _ in range(3):
            rng.shuffle(ws)
            runs = [ws[i : i + 9] for i in range(0, len(ws), 9)]
            for r, x in zip(runs, read([" ".join(r) for r in runs], t + "/model")):
                x = x.split()
                if len(x) == len(r):
                    bad |= {w for w, y in zip(r, x) if y != want[w]}
            n.append(len(bad))
    bad |= {w for w in ws if lex[w][0] == "hand"}
    with open(sys.argv[3], "w", encoding="utf8") as f:
        for w in sorted(bad):
            f.write(f"{w}\t{words[w]}\n")
    print(f"words {len(words)}, misread alone {n[0]}, alone or in a run {n[1:]}, {os.path.getsize(sys.argv[3])} bytes", collections.Counter(lex[w][0] for w in bad))


if __name__ == "__main__":
    main()
