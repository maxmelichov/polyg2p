#!/usr/bin/env python3
"""The case of Russian abbreviations, measured on sentences whose writer spelled the noun out.

    ru_case_test.py select TEXT.txt [TEXT.txt ...] --out ROWS.tsv [--max 400] [--without OTHER_ROWS.tsv]
    ru_case_test.py score ROWS.tsv [--data DATA_DIR] [--show 20]          (G2P: the program, target/release/g2p)

select   lines that hold one of the nouns below exactly once, in a singular form, before what an abbreviation has after it (a name in a
         capital, or a number); the noun is put into its abbreviation. At most --max rows of one abbreviation, drawn with a fixed seed.
         Plurals that are spelled like a singular (города, улицы, статьи) stay in.
score    right = `g2p ru --text` says the line with the abbreviation in the same words as the line as it was written. Every third row, by the
         sha256 of the written line, is `aside`; --show prints wrong rows of the other part only.
"""
from __future__ import annotations

import argparse
import collections
import hashlib
import os
import random
import re
import subprocess

G2P = os.environ.get("G2P", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "release", "g2p"))
NAME = r"(?= [А-ЯЁ][а-яё]{2,})"
NOUNS = [
    ("г.", r"\bгород(?:а|у|ом|е)?" + NAME),
    ("ул.", r"\bулиц(?:а|ы|е|у|ей)" + NAME),
    ("пл.", r"(?<=[а-яё] )площад(?:ь|и|ью)" + NAME),
    ("обл.", r"(?<=(?:ская|ской|скую) )област(?:ь|и|ью)\b(?! [а-яё]*ск)"),
    ("стр.", r"\bстраниц(?:а|ы|е|у|ей)(?= \d)"),
    ("проф.", r"\bпрофессор(?:а|у|ом|е)?" + NAME),
    ("д.", r"\bдом(?:а|у|ом|е)?(?= \d)"),
    ("кв.", r"\bквартир(?:а|ы|е|у|ой)(?= \d)"),
    ("№", r"\bномер(?:а|у|ом|е)?(?= \d)"),
    ("ст.", r"\bстать(?:я|и|е|ю|ёй|ей)(?= \d)"),
    ("гл.", r"\bглав(?:а|ы|е|у|ой)(?= \d)"),
]


def rows(path):
    with open(path, encoding="utf8") as f:
        return [line.rstrip("\n").split("\t") for line in f]


def aside(line):
    return int(hashlib.sha256(line.encode()).hexdigest(), 16) % 3 == 0


def select(a):
    seen = {r[2] for r in rows(a.without)} if a.without else set()
    found = []
    for path in a.text:
        with open(path, encoding="utf8") as f:
            for line in f:
                line = line.rstrip("\n").replace("\t", " ").strip()
                for short, pattern in NOUNS:
                    m = list(re.finditer(pattern, line))
                    if len(m) == 1 and line not in seen:
                        seen.add(line)
                        found.append((short, line[: m[0].start()] + short + line[m[0].end():], line))
    random.Random(1).shuffle(found)
    n = collections.Counter()
    with open(a.out, "w", encoding="utf8") as f:
        for r in found:
            if n[r[0]] < a.max:
                n[r[0]] += 1
                f.write("\t".join(r) + "\n")
    print(sum(n.values()), dict(n))


def score(a):
    r = rows(a.rows)

    def read(column):
        cmd = [G2P, "ru", "--text"] + (["--data", a.data] if a.data else [])
        out = subprocess.run(cmd, input="".join(x[column] + "\n" for x in r), capture_output=True, text=True, check=True).stdout.split("\n")
        return [re.sub(r"\W+", " ", x).strip() for x in out[: len(r)]]

    n, ok, wrong = collections.Counter(), collections.Counter(), []
    for (short, abbreviated, line), x, y in zip(r, read(1), read(2)):
        part = "aside" if aside(line) else "used"
        for key in ((part, short), (part, "all")):
            n[key] += 1
            ok[key] += x == y
        if x != y and part == "used":
            wrong.append((short, abbreviated, x))
    for part in ("used", "aside"):
        print(part, " ".join(f"{s} {ok[part, s]}/{n[part, s]}" for s in ["all"] + [k for k, _ in NOUNS] if n[part, s]), f"= {100 * ok[part, 'all'] / max(n[part, 'all'], 1):.1f}%")
    for w in wrong[: a.show]:
        print(" | ".join(w))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("select")
    s.add_argument("text", nargs="+")
    s.add_argument("--out", required=True)
    s.add_argument("--max", type=int, default=400)
    s.add_argument("--without")
    s = sub.add_parser("score")
    s.add_argument("rows")
    s.add_argument("--data")
    s.add_argument("--show", type=int, default=0)
    a = ap.parse_args()
    {"select": select, "score": score}[a.cmd](a)


if __name__ == "__main__":
    main()
