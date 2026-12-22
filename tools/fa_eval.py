# /// script
# requires-python = ">=3.10"
# ///
"""Score Persian sentences: phoneme error rate, word accuracy, readings of the marked homograph.

SET  hr-dev   HomoRich (CC0) sentences of bucket 0, the first 1500 after a fixed shuffle (read while tuning)
     hr-test  the N after them: never trained on, never looked at
     sb-dev, sb-test  SentenceBench (GPL, evaluation only), bucket 0 of sha256(text) is test
DIR has homorich/all.tsv (text, phonemes, homograph, its reading, source) and sentbench/SentenceBench.csv.

usage: G2P_CLI=target/release/g2p uv run tools/fa_eval.py DIR SET [--n 5000] [--data DATA_DIR] [--espeak] [--clean] [--show 20]"""
import argparse
import collections
import csv
import hashlib
import os
import random
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fa_align import norm  # noqa: E402


def bucket(t):
    return int(hashlib.sha256(t.encode()).hexdigest(), 16) % 5


def gold(p):
    p = re.sub(r"(?<=\w)-(e|ye)\b", r"\1", p).replace("-o ", " o ").replace("-", "")
    return digraphs(re.sub(r"[^A-Za-z ]", "", p.replace("ow", "o").replace("w", "v").replace("ov ", "o ")))


def digraphs(p):
    """Some rows write sh ch gh zh for S C q Z; s + h of a plural is folded the same way on both sides."""
    for a, b in (("sh", "S"), ("ch", "C"), ("gh", "q"), ("zh", "Z")):
        p = p.replace(a, b)
    return p


def ours(s):
    s = re.sub("[ˈˌː.,!?;:]", "", s)
    for a, b in (("ʤ", "\1"), ("dʒ", "\1"), ("ʧ", "C"), ("tʃ", "C"), ("j", "y"), ("\1", "j"), ("ɑ", "A"), ("ʃ", "S"), ("ʒ", "Z"), ("ɢ", "q"), ("q1", "q"),
                 ("ʔ", ""), ("ŋ", "n"), ("ɡ", "g"), ("æ", "a"), ("mb", "nb")):
        s = s.replace(a, b)
    return digraphs(s)


def lev(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[-1]


def common(a, b):
    """Words of the longest common subsequence."""
    d = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            d[i + 1][j + 1] = max(d[i][j + 1], d[i + 1][j], d[i][j] + (x == y))
    return d[-1][-1]


def unseen(rows, d):
    """The rows whose sentence is not in the training buckets of HomoRich and shares no run of six words with one that is.
    HomoRich has rearranged copies of its sentences, and SentenceBench took sentences from the same corpora."""
    words = lambda t: re.findall(r"\w+", norm(t).replace("\u200c", ""))
    runs = lambda w: {" ".join(w)} | {" ".join(w[i : i + 6]) for i in range(len(w) - 5)}
    want, seen = [runs(words(r[0])) for r in rows], set()
    every = set().union(*want)
    for l in open(d + "/homorich/all.tsv", encoding="utf8"):
        t = l.split("\t")[0]
        if bucket(norm(t)):
            seen |= runs(words(t)) & every
    return [r for r, w in zip(rows, want) if not w & seen]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("dir")
    ap.add_argument("set", choices=["hr-dev", "hr-test", "sb-dev", "sb-test"])
    ap.add_argument("--n", type=int, default=5000)
    ap.add_argument("--data", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "../bindings/python/python/polyg2p/data"))
    ap.add_argument("--espeak", action="store_true")
    ap.add_argument("--clean", action="store_true", help="only sentences that share nothing with the training text")
    ap.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    rows = []
    if a.set.startswith("hr"):
        for l in open(a.dir + "/homorich/all.tsv", encoding="utf8"):
            c = l.rstrip("\n").split("\t")
            if len(c) >= 5 and c[1] and not re.search("[0-9A-Za-z۰-۹]", c[0]) and bucket(norm(c[0])) == 0:
                rows.append(c[:5])
        random.Random(5).shuffle(rows)
        rows = rows[:1500][: a.n] if a.set == "hr-dev" else rows[1500 : 1500 + a.n]
    else:
        for r in csv.DictReader(open(a.dir + "/sentbench/SentenceBench.csv", encoding="utf-8-sig")):
            if (bucket(r["grapheme"]) == 0) == (a.set == "sb-test"):
                rows.append((r["grapheme"], r["phoneme"], r["homograph word"], r["pronunciation"], r["dataset"]))
    if a.clean:
        rows = unseen(rows, a.dir)
    text = [re.sub(r"\s+", " ", r[0]).strip() for r in rows]
    cli = os.environ.get("G2P_CLI", "g2p")
    systems = {"polyg2p": subprocess.run([cli, "fa", "--data", a.data], input="\n".join(text) + "\n", capture_output=True, text=True).stdout.split("\n")}
    if a.espeak:
        systems["espeak"] = [" ".join(subprocess.run(["espeak-ng", "-v", "fa", "-q", "--ipa", t], capture_output=True, text=True, errors="replace").stdout.split()) for t in text]
    for name, out in systems.items():
        err = tot = ok = n = 0
        homo, bad = collections.defaultdict(lambda: [0, 0]), []
        for r, o in zip(rows, out):
            g, h = gold(r[1]), ours(o)
            x, y = g.replace(" ", ""), h.replace(" ", "")
            e = lev(y, x)
            err, tot = err + e, tot + len(x)
            ok, n = ok + common(g.split(), h.split()), n + len(g.split())
            if e:
                bad.append((r[0], g, h))
            if r[2] and r[3] and r[3] != "None":
                homo[r[4]][0] += gold(r[3]).strip() in y or gold(r[3]).strip() in h
                homo[r[4]][1] += 1
        print(f"{name:8} {a.set} n {len(rows)}  PER {err / tot:.2%}  words {ok / n:.1%}  " + "  ".join(f"homographs[{k}] {x}/{y} {x / y:.1%}" for k, (x, y) in homo.items()))
        if name == "polyg2p" and a.show and a.set.endswith("dev"):
            for b in random.Random(1).sample(bad, min(a.show, len(bad))):
                print("  ", *b, sep="\n     ")


if __name__ == "__main__":
    main()
