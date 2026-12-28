# /// script
# requires-python = ">=3.10"
# ///
"""Persian: `fa-read.tsv`, the words the reading model (fa.g2p) misreads when they stand alone. Trained on sentences, it knows a word
by its neighbours; a single word it reads worse (قلم qolam). For each word that the sentences of HomoRich-G2P-Persian (CC0,
aligned by tools/fa_align.py) read in one way, at least 3 times and in 90% of the cases, and that the model alone reads otherwise,
the list has that reading. It is used for a word on its own only (fourth column, src/reader.rs). The past tense of "to go" is raft-; the data
write about half of رفتم, رفتیم, رفتید with o (roft-, "swept"), also where the sentence says "went", so the model does too. These forms are
listed with a, for sentences as well.

usage: uv run tools/fa_read_words.py HOMORICH_ALIGNED.jsonl OUT.tsv --cli g2p --data DIR      (DIR without a fa-read.tsv)
"""
import argparse
import collections
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fa_align as F


WENT = re.compile("(ن|می|نمی)?رفت(م|ی|یم|ید|ند)?")
# read this way in every sentence too; the last letter is open for the ezafe
UNITS = {"کیلومتر": "کېلۆمِت\tر", "کیلوگرم": "کېلۆگَر\tم", "سلسیوس": "سِلسېيۇ\tس", "بخیر": "بِخِي\tر", "چهار": "چَهٲ\tر", "به": "بِٮ"}
# short words that the model reads with an ezafe or as another word when they stand alone, by hand
ALONE = {"ده": "دَه", "هفده": "هِفدَه", "هیجده": "هِجدَه", "اطلاعات": "ءِتِّلٲءٲت"}


def readings(path):
    """word -> its sounded spellings with counts, the ezafe left out; rows of the test part (k == 0) are not used"""
    vocab = collections.defaultdict(collections.Counter)
    for l in open(path, encoding="utf8"):
        r = json.loads(l)
        if r["k"] == 0:
            continue
        t = r["t"]
        for m in re.finditer(r"[^\s.,،؛:!؟?()«»\"\-…‌]+", t):
            a, b = m.span()
            # not a part of a word with a ZWNJ
            if a and t[a - 1] == F.ZWNJ or b < len(t) and t[b] == F.ZWNJ or b - a < 2 or not all(ch in F.OWN for ch in m[0]):
                continue
            own = [("غ" if t[k] == "غ" else F.WRITE_C.get(r["c"][k], "?")) + F.WRITE_V[r["v"][k]] + ("ّ" if r["g"][k] == "1" else "") for k in range(a, b)]
            if own[-1] == "يِ" and own[-2][-1] in "ٲۇۆ":
                # برای, روی: the letter is written, so it is heard without the ezafe too
                own[-1] = "ي"
            elif own[-1][0] != "ٮ":
                own[-1] = re.sub("(يِ|ِ)(?=ّ?$)", "", own[-1])
            # a word in silent ه: آستٲنِٮيِ is آستٲنٮِ with the ezafe
            s = re.sub("ِٮيِ$", "ٮِ", "".join(own))
            vocab[m[0]][s.replace("رُفت", "رَفت") if WENT.fullmatch(m[0]) else s] += 1
    return vocab


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("rows")
    ap.add_argument("out")
    ap.add_argument("--cli", required=True)
    ap.add_argument("--data", required=True)
    a = ap.parse_args()
    rows = []
    for w, c in readings(a.rows).items():
        s, n = c.most_common(1)[0]
        if n >= 3 and n >= 0.9 * sum(c.values()) and "?" not in s:
            rows.append((w, s))
    say = lambda xs: subprocess.run([a.cli, "fa", "--data", a.data], input="\n".join(xs), capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
    out = [(w, s) for (w, s), x, y in zip(rows, say([r[0] for r in rows]), say([r[1] for r in rows])) if x != y or WENT.fullmatch(w)]
    with open(a.out, "w", encoding="utf8") as f:
        f.writelines(f"{w}\t{s}\n" if WENT.fullmatch(w) else f"{w}\t{s}\t\t1\n" for w, s in sorted((dict(out) | ALONE).items()) if w not in UNITS)
        f.writelines(f"{w}\t{s}\n" for w, s in UNITS.items())
    print(len(rows), "words,", len(out), "read otherwise alone", file=sys.stderr)


if __name__ == "__main__":
    main()
